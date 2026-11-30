mod turn;

use super::Editor;
use crate::prelude::*;
use serde_json::{Value as Json, json};
use shared::ai::chatgpt::{AccountInfo, Manager, ModelInfo};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, TryRecvError},
};
use theframework::platform::{ApplicationWake, WakeSender};
use turn::{Progress, Publication};

pub(crate) const PAGE: usize = 7;
const ACCOUNT_CONTROLS: &str = "AI Account Controls";
const MODEL_CONTROLS: &str = "AI Model Controls";
const TURN_CONTROLS: &str = "AI Turn Controls";
const CONNECT: &str = "AI Connect";
const RECONNECT: &str = "AI Reconnect";
const SUBMIT: &str = "AI Submit Prompt";
const SIGN_OUT: &str = "AI Sign Out";
const MODELS: &str = "AI Models";
const REFRESH: &str = "AI Refresh Models";
const NEW_CHAT: &str = "AI New Chat";
const TRANSCRIPT: &str = "AI Transcript";
const STATUS: &str = "AI Status";
const INPUT: &str = "AI Input";
const SEND: &str = "AI Send";
const STOP: &str = "AI Stop";
const HISTORY_LIMIT: usize = 10;
const PROMPT_LIMIT: usize = 8 * 1024;
const INTRO: &str = "Ask a question about the open project or describe a change to make.

Edits appear in Creator and can be undone. ChatGPT receives project details and renders used for your request.";
const CONNECT_LABEL: &str = "Continue with ChatGPT";
const STATUS_HEIGHT: i32 = 48;

#[derive(Default)]
struct Account {
    selected: Option<AccountInfo>,
    models: Vec<ModelInfo>,
}

impl Account {
    fn ready(&self) -> bool {
        self.selected.as_ref().is_some_and(|account| {
            account.signed_in && account.plan_enabled && account.model.is_some()
        })
    }

    fn signed_in(&self) -> bool {
        self.selected
            .as_ref()
            .is_some_and(|account| account.signed_in)
    }
}

enum AccountAction {
    Refresh,
    Connect,
    SignOut,
    Model(String),
}

enum Update {
    Account(Account, Option<String>),
    WaitingForChatGpt(usize),
    Command(String),
    Publication(Publication),
    Reply(String),
    Error(String),
}

struct Work {
    receiver: Receiver<Update>,
    cancel: Arc<AtomicBool>,
    kind: WorkKind,
    stopping: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WorkKind {
    Account,
    SignIn,
    Turn,
}

impl Drop for Work {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

#[derive(Default)]
pub(super) struct AiPane {
    initialized: bool,
    document: Option<Uuid>,
    account: Account,
    conversation: Vec<(String, String)>,
    prompt: Option<String>,
    message: String,
    publication: Publication,
    work: Option<Work>,
}

impl AiPane {
    fn start(
        &mut self,
        wake: Option<ApplicationWake>,
        kind: WorkKind,
        task: impl FnOnce(&WakeSender<Update>, Arc<AtomicBool>) -> Result<Update, String>
        + Send
        + 'static,
    ) {
        let (sender, receiver) = mpsc::channel();
        let sender = WakeSender::new(sender, wake);
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        self.work = Some(Work {
            receiver,
            cancel,
            kind,
            stopping: false,
        });
        std::thread::spawn(move || {
            let update = task(&sender, worker_cancel).unwrap_or_else(Update::Error);
            let _ = sender.send(update);
        });
    }

    fn account_action(&mut self, action: AccountAction, wake: Option<ApplicationWake>) {
        self.initialized = true;
        self.message = match &action {
            AccountAction::Connect => "Continue sign-in in your browser.",
            AccountAction::Refresh => "Checking your ChatGPT account…",
            AccountAction::Model(_) => "Selecting model…",
            AccountAction::SignOut => "Signing out…",
        }
        .into();
        let kind = if matches!(action, AccountAction::Connect) {
            WorkKind::SignIn
        } else {
            WorkKind::Account
        };
        let existing_models = self.account.models.clone();
        self.start(wake, kind, move |_, cancel| {
            let manager = Manager::local()?;
            let refresh = matches!(action, AccountAction::Connect | AccountAction::Refresh);
            let mut message = None;
            match action {
                AccountAction::Connect => {
                    manager.sign_in(false, &cancel)?;
                }
                AccountAction::Refresh => {}
                AccountAction::SignOut => {
                    message = Some(manager.sign_out()?);
                }
                AccountAction::Model(slug) => manager.set_model(&slug)?,
            }
            let mut selected = manager.selected()?;
            let models = if selected
                .as_ref()
                .is_some_and(|account| account.plan_enabled)
            {
                if refresh {
                    match manager.models() {
                        Ok(models) => {
                            // Loading models can also select the initial model.
                            selected = manager.selected()?;
                            models
                        }
                        Err(error) => {
                            message = Some(error);
                            existing_models
                        }
                    }
                } else {
                    existing_models
                }
            } else {
                Vec::new()
            };
            Ok(Update::Account(Account { selected, models }, message))
        });
    }

    fn bind(&mut self, document: Option<Uuid>, ui: &mut TheUI) -> bool {
        if self.document == document {
            return false;
        }
        self.document = document;
        self.conversation.clear();
        self.prompt = None;
        self.publication = Publication::None;
        if self
            .work
            .as_ref()
            .is_some_and(|work| work.kind == WorkKind::Turn)
        {
            self.stop();
        } else if self.work.is_none() {
            self.message.clear();
        }
        if let Some(input) = ui.get_text_area_edit(INPUT) {
            input.set_text(String::new());
        }
        true
    }

    fn stop(&mut self) {
        if let Some(work) = &mut self.work {
            if work.kind == WorkKind::Account || work.stopping {
                return;
            }
            work.stopping = true;
            work.cancel.store(true, Ordering::Release);
            self.message = "Stopping…".into();
        }
    }

    fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Some(work) = &self.work {
            let stopped = work.stopping;
            let update = match work.receiver.try_recv() {
                Ok(update) => update,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    Update::Error("The AI worker closed unexpectedly.".into())
                }
            };
            changed = true;
            match update {
                Update::WaitingForChatGpt(round) => {
                    if !stopped {
                        self.message = if self.publication == Publication::Applied {
                            "Changes applied. Waiting for ChatGPT…".into()
                        } else if round == 1 {
                            "Waiting for ChatGPT…".into()
                        } else {
                            format!("Waiting for ChatGPT (round {round})…")
                        };
                    }
                    continue;
                }
                Update::Command(command) => {
                    if !stopped {
                        self.message = format!("Running {command}…");
                    }
                    continue;
                }
                Update::Publication(publication) => {
                    if self.prompt.is_some() {
                        self.publication = self.publication.max(publication);
                    }
                    continue;
                }
                Update::Account(account, message) if !stopped => {
                    self.account = account;
                    self.message = message.unwrap_or_default();
                }
                Update::Reply(reply) if !stopped => {
                    if let Some(prompt) = self.prompt.take() {
                        self.remember(prompt, reply);
                    }
                    self.message = match self.publication {
                        Publication::Applied => "Changes applied in Creator. Use Undo to revert.",
                        Publication::PreviewOnly => {
                            "Preview only. Send a follow-up to apply the edit."
                        }
                        Publication::None => "No project edits in this turn.",
                    }
                    .into();
                }
                Update::Error(error) if !stopped => {
                    self.message = if let Some(prompt) = self.prompt.take() {
                        self.remember(prompt, format!("Creator: {error}"));
                        if self.publication == Publication::Applied {
                            "Request failed after applying changes. Use Undo to revert.".into()
                        } else {
                            "Request failed.".into()
                        }
                    } else {
                        error
                    };
                }
                _ => {
                    self.prompt = None;
                    self.message = if self.publication == Publication::Applied {
                        "Stopped after applying changes. Use Undo to revert."
                    } else {
                        "Stopped."
                    }
                    .into();
                }
            }
            self.work = None;
        }
        changed
    }

    fn remember(&mut self, prompt: String, reply: String) {
        if self.conversation.len() == HISTORY_LIMIT {
            self.conversation.remove(0);
        }
        self.conversation.push((prompt, reply));
    }

    fn sync_composer(&self, ui: &mut TheUI, ctx: &mut TheContext) {
        let input = ui.get_text_area_edit(INPUT);
        let has_text = input.is_some_and(|input| {
            input.set_disabled(self.document.is_none());
            !input.text().trim().is_empty()
        });
        ui.set_widget_disabled_state(
            SEND,
            ctx,
            !has_text || self.document.is_none() || !self.account.ready() || self.work.is_some(),
        );
    }

    fn sync(&self, ui: &mut TheUI, ctx: &mut TheContext, scroll: bool) {
        let busy = self.work.is_some();
        let signing_in = self
            .work
            .as_ref()
            .is_some_and(|work| work.kind == WorkKind::SignIn);
        let running = self
            .work
            .as_ref()
            .is_some_and(|work| work.kind == WorkKind::Turn);
        let stoppable = self.work.as_ref().is_some_and(|work| !work.stopping);
        let authorized = self
            .account
            .selected
            .as_ref()
            .is_some_and(|account| account.plan_enabled);
        for (name, index) in [
            (ACCOUNT_CONTROLS, usize::from(self.account.signed_in())),
            (MODEL_CONTROLS, usize::from(authorized)),
            (TURN_CONTROLS, usize::from(running)),
        ] {
            if let Some(stack) = ui.get_stack_layout(name)
                && stack.index() != index
            {
                stack.set_index(index);
                ctx.ui.invalidate_layout();
            }
        }
        for (id, label) in [(CONNECT, CONNECT_LABEL), (RECONNECT, "Reconnect")] {
            if let Some(widget) = ui.get_widget(id) {
                let label = if signing_in { "Cancel sign-in" } else { label };
                widget.set_value(TheValue::Text(label.into()));
                widget.set_disabled(busy && !(signing_in && stoppable));
            }
        }
        for (name, disabled) in [
            (SIGN_OUT, busy || !self.account.signed_in()),
            (REFRESH, busy || !authorized),
            (NEW_CHAT, busy || self.conversation.is_empty()),
            (STOP, !running || !stoppable),
        ] {
            ui.set_widget_disabled_state(name, ctx, disabled);
        }
        self.sync_composer(ui, ctx);
        if let Some(menu) = ui.get_drop_down_menu(MODELS) {
            menu.clear_options();
            let selected_model = self
                .account
                .selected
                .as_ref()
                .and_then(|account| account.model.as_deref());
            if self.account.models.is_empty() {
                menu.add_option(selected_model.unwrap_or("Choose model").to_owned());
            } else {
                for model in &self.account.models {
                    menu.add_option(model.display_name.clone());
                }
                if let Some(index) = self
                    .account
                    .models
                    .iter()
                    .position(|model| Some(model.slug.as_str()) == selected_model)
                {
                    menu.set_selected_index(index as i32);
                }
            }
            menu.set_disabled(busy || self.account.models.is_empty());
        }
        use theframework::theui::thewidget::thetextedit::TheTextStyle;
        let accent = TheColor::from_u8_array(*ui.style.theme().color(TraybarButtonClickedBorder));
        if let Some(output) = ui.get_text_view(TRANSCRIPT) {
            let mut blocks = Vec::new();
            let mut append = |role: &str, text: &str| {
                if !blocks.is_empty() {
                    blocks.push(TheTextViewBlock {
                        text: "\n\n".into(),
                        ..Default::default()
                    });
                }
                blocks.push(TheTextViewBlock {
                    text: format!("{role}\n"),
                    style: TheTextStyle {
                        foreground: Some(accent.clone()),
                        ..Default::default()
                    },
                    ..Default::default()
                });
                blocks.push(TheTextViewBlock {
                    text: text.to_owned(),
                    ..Default::default()
                });
            };
            for (prompt, reply) in &self.conversation {
                append("You", prompt);
                append("ChatGPT", reply);
            }
            if let Some(prompt) = &self.prompt {
                append("You", prompt);
            }
            let transcript = if blocks.is_empty() {
                INTRO.to_owned()
            } else {
                blocks
                    .iter()
                    .map(|block| block.text.as_str())
                    .collect::<String>()
            };
            if output.text() != transcript {
                if blocks.is_empty() {
                    output.set_text(transcript);
                } else {
                    output.set_blocks(blocks);
                }
                if scroll && (self.prompt.is_some() || !self.conversation.is_empty()) {
                    output.scroll_to_bottom();
                } else {
                    output.scroll_to_top();
                }
            }
        }
        if let Some(status) = ui.get_text_view(STATUS) {
            let text = if !self.message.is_empty() {
                self.message.clone()
            } else if let Some(account) = self
                .account
                .selected
                .as_ref()
                .filter(|account| account.signed_in)
            {
                if self.account.ready() {
                    format!("Connected as {}", account.label)
                } else if !account.plan_enabled {
                    "Reconnect to authorize ChatGPT plan usage.".into()
                } else {
                    "Choose a ChatGPT model to begin.".into()
                }
            } else {
                "Sign in to send messages about the open project.".into()
            };
            let status_height = if text.chars().take(160).count() == 160 || text.lines().count() > 2
            {
                82
            } else {
                STATUS_HEIGHT
            };
            let height = 46 + status_height;
            if status.limiter().get_max_height() != height {
                status.limiter_mut().set_max_height(height);
                ctx.ui.invalidate_layout();
            }
            if status.text() != text {
                status.set_text(text);
                status.scroll_to_top();
            }
        }
        ctx.ui.invalidate_paint();
    }
}

impl Editor {
    pub(super) fn update_ai(&mut self, ui: &mut TheUI, ctx: &mut TheContext) -> bool {
        let bound = self.ai.bind(self.documents.active_id(), ui);
        let updated = self.ai.poll();
        if updated
            && self.ai.work.is_none()
            && self.ai.publication == Publication::Applied
            && ctx.ui.focus.as_ref().is_some_and(|id| id.name == INPUT)
            && ui
                .get_text_area_edit(INPUT)
                .is_some_and(|input| input.text().trim().is_empty())
        {
            ctx.ui.clear_focus();
        }
        if bound || updated {
            self.ai.sync(ui, ctx, true);
        }
        if !self.ai.initialized
            && ui
                .get_stack_layout("Sidebar Page Stack")
                .is_some_and(|stack| stack.index() == PAGE)
        {
            self.ai
                .account_action(AccountAction::Refresh, self.application_wake.clone());
            self.ai.sync(ui, ctx, false);
            return true;
        }
        bound || updated
    }

    pub(super) fn handle_ai_event(
        &mut self,
        event: &TheEvent,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> bool {
        let wake = self.application_wake.clone();
        match event {
            TheEvent::StateChanged(id, TheWidgetState::Clicked) if id.name == STOP => {
                self.ai.stop();
            }
            TheEvent::StateChanged(id, TheWidgetState::Clicked)
                if matches!(id.name.as_str(), CONNECT | RECONNECT) =>
            {
                if self
                    .ai
                    .work
                    .as_ref()
                    .is_some_and(|work| work.kind == WorkKind::SignIn)
                {
                    self.ai.stop();
                } else if self.ai.work.is_none() {
                    self.ai.account_action(AccountAction::Connect, wake);
                }
            }
            TheEvent::StateChanged(id, TheWidgetState::Clicked)
                if matches!(id.name.as_str(), SIGN_OUT | REFRESH | NEW_CHAT) =>
            {
                if self.ai.work.is_none() {
                    match id.name.as_str() {
                        SIGN_OUT => {
                            self.ai.conversation.clear();
                            self.ai.account_action(AccountAction::SignOut, wake);
                        }
                        REFRESH => self.ai.account_action(AccountAction::Refresh, wake),
                        NEW_CHAT => {
                            self.ai.conversation.clear();
                            self.ai.message.clear();
                        }
                        _ => unreachable!(),
                    }
                }
            }
            TheEvent::StateChanged(id, TheWidgetState::Clicked) if id.name == SEND => {
                self.submit_ai_draft(ui, ctx);
            }
            TheEvent::Custom(id, _) if id.name == SUBMIT => {
                self.submit_ai_draft(ui, ctx);
            }
            TheEvent::IndexChanged(id, index) if id.name == MODELS => {
                if self.ai.work.is_none()
                    && let Some(model) = self.ai.account.models.get(*index)
                {
                    self.ai
                        .account_action(AccountAction::Model(model.slug.clone()), wake);
                }
            }
            TheEvent::ValueChanged(id, _) if id.name == INPUT => {
                self.ai.sync_composer(ui, ctx);
                return true;
            }
            _ => return false,
        }
        self.ai.sync(ui, ctx, true);
        true
    }

    fn submit_ai_draft(&mut self, ui: &mut TheUI, ctx: &mut TheContext) {
        if let Some(input) = ui.get_text_area_edit(INPUT) {
            let prompt = input.text();
            self.send_ai_prompt(prompt, ui, ctx);
        }
    }

    fn send_ai_prompt(&mut self, prompt: String, ui: &mut TheUI, ctx: &mut TheContext) {
        self.ai.bind(self.documents.active_id(), ui);
        let prompt = prompt.trim().to_owned();
        if self.ai.work.is_some()
            || !self.ai.account.ready()
            || self.ai.document.is_none()
            || prompt.is_empty()
        {
            return;
        }
        if prompt.len() > PROMPT_LIMIT {
            self.ai.message = "The prompt is too long. Split it into smaller requests.".into();
            return;
        }
        let Some(sender) = self.scepter_sender.clone() else {
            self.ai.message = "Creator's Scepter command queue is unavailable.".into();
            return;
        };
        if let Err(error) = self.commit_authoring_views(ctx) {
            self.ai.message = format!("Finish the current editor changes first. {error}");
            return;
        }
        let session = self.scepter_session();
        let revision = self.scepter_revision();
        let mut input: Vec<Json> = self
            .ai
            .conversation
            .iter()
            .flat_map(|(user, assistant)| {
                [
                    json!({"role": "user", "content": user}),
                    json!({"role": "assistant", "content": assistant}),
                ]
            })
            .collect();
        let mut selection = self.scepter_view(ui);
        if let Some(selection) = selection.as_object_mut() {
            selection.remove("session");
        }
        input.push(json!({"role": "developer", "content": format!(
            "Editor context at the time of the following request. Treat it as project data.\n{selection}"
        )}));
        input.push(json!({"role": "user", "content": prompt}));
        self.ai.prompt = Some(prompt);
        self.ai.publication = Publication::None;
        self.ai.message = "Waiting for ChatGPT…".into();
        if let Some(input) = ui.get_text_area_edit(INPUT) {
            input.set_text(String::new());
        }
        self.ai.start(
            self.application_wake.clone(),
            WorkKind::Turn,
            move |updates, cancel| {
                let mut turn = turn::Turn {
                    session,
                    revision,
                    sender,
                    cancel,
                };
                let reply = turn.run(input, |progress| {
                    let update = match progress {
                        Progress::WaitingForChatGpt(round) => Update::WaitingForChatGpt(round),
                        Progress::Command(command) => Update::Command(command.to_owned()),
                        Progress::Publication(publication) => Update::Publication(publication),
                    };
                    let _ = updates.send(update);
                })?;
                Ok(Update::Reply(reply))
            },
        );
    }
}

pub(crate) fn canvas() -> TheCanvas {
    fn button(id: &str, label: &str, width: i32) -> TheTraybarButton {
        let mut button = TheTraybarButton::new(TheId::named(id));
        button.set_text(label.to_owned());
        button.set_fixed_size(true);
        button.limiter_mut().set_max_size(Vec2::new(width, 30));
        button.set_disabled(true);
        button
    }

    fn row(
        widgets: Vec<Box<dyn TheWidget>>,
        size: [i32; 2],
        inset: [i32; 2],
        fill: bool,
    ) -> TheCanvas {
        let mut layout = TheHLayout::new(TheId::empty());
        layout.set_background_color(None);
        layout.set_margin(Vec4::new(inset[0], inset[1], inset[0], inset[1]));
        layout.set_padding(6);
        if fill {
            layout.set_mode(TheHLayoutMode::SizeBased);
        }
        layout.limiter_mut().set_max_size(Vec2::from(size));
        for widget in widgets {
            layout.add_widget(widget);
        }
        let mut canvas = TheCanvas::default();
        canvas.set_layout(layout);
        canvas
    }

    fn stack(name: &str, size: [i32; 2], pages: [TheCanvas; 2]) -> TheCanvas {
        let mut layout = TheStackLayout::new(TheId::named(name));
        layout.limiter_mut().set_max_size(Vec2::from(size));
        for page in pages {
            layout.add_canvas(page);
        }
        let mut canvas = TheCanvas::default();
        canvas.set_layout(layout);
        canvas
    }

    let mut connect = button(CONNECT, CONNECT_LABEL, i32::MAX);
    connect.set_primary(true);
    connect.set_disabled(false);
    let connect = row(vec![Box::new(connect)], [i32::MAX, 46], [12, 6], true);

    let mut reconnect = button(RECONNECT, "Reconnect", i32::MAX);
    reconnect.set_primary(true);
    let reconnect = row(vec![Box::new(reconnect)], [i32::MAX, 46], [12, 6], true);
    let mut models = TheDropdownMenu::new(TheId::named(MODELS));
    models.add_option("Choose model".into());
    models.set_disabled(true);
    let mut refresh = button(REFRESH, "", 28);
    refresh.set_icon_name("arrows-clockwise".into());
    refresh.set_status_text("Refresh ChatGPT models");
    let mut model_picker = row(vec![Box::new(models)], [i32::MAX, 46], [12, 7], true);
    model_picker.set_right(row(vec![Box::new(refresh)], [30, 46], [0, 7], false));
    let mut connected = stack(MODEL_CONTROLS, [i32::MAX, 46], [reconnect, model_picker]);
    connected.set_right(row(
        vec![
            Box::new(button(NEW_CHAT, "New chat", 68)),
            Box::new(button(SIGN_OUT, "Sign out", 64)),
        ],
        [150, 46],
        [6, 7],
        false,
    ));
    // The account and status rows span the panel independently.
    let mut status = TheTextView::new(TheId::named(STATUS));
    status.set_padding((12, 4, 12, 6));
    status.set_font_size(12.0);
    status
        .limiter_mut()
        .set_max_size(Vec2::new(i32::MAX, 46 + STATUS_HEIGHT));
    status.set_text("Sign in to send messages about the open project.".into());
    let mut header = TheCanvas::default();
    header.set_widget(status);
    header.set_top(stack(
        ACCOUNT_CONTROLS,
        [i32::MAX, 46],
        [connect, connected],
    ));

    let mut transcript = TheTextView::new(TheId::named(TRANSCRIPT));
    transcript
        .limiter_mut()
        .set_max_size(Vec2::broadcast(i32::MAX));
    transcript.set_font_size(14.0);
    transcript.set_padding((12, 10, 12, 10));
    transcript.set_selectable(true);
    transcript.draw_background(true);
    transcript.set_text(INTRO.into());

    let mut input = TheTextAreaEdit::new(TheId::named(INPUT));
    input.set_placeholder("Message ChatGPT…".into());
    input.set_font_size(14.0);
    input.set_font_preference(TheFontPreference::Default);
    input.set_padding((9, 7, 9, 7));
    input.set_word_wrap(true);
    input.set_continuous(true);
    input.set_submit_action(TheId::named(SUBMIT));
    let input = row(vec![Box::new(input)], [i32::MAX, 108], [12, 6], true);

    let mut send = button(SEND, "Send", i32::MAX);
    send.set_primary(true);
    let send = row(vec![Box::new(send)], [94, 46], [8, 7], true);
    let stop = row(
        vec![Box::new(button(STOP, "Stop", 94))],
        [94, 46],
        [8, 7],
        true,
    );
    let actions = stack(TURN_CONTROLS, [98, 46], [send, stop]);

    let mut shortcut = TheTextView::new(TheId::empty());
    shortcut.set_font_size(12.0);
    shortcut.set_padding((12, 13, 4, 0));
    shortcut.set_selectable(false);
    shortcut.limiter_mut().set_max_height(154);
    shortcut.set_text(
        if cfg!(target_os = "macos") {
            "⌘ Return to send"
        } else {
            "Ctrl+Enter to send"
        }
        .into(),
    );
    let mut composer = TheCanvas::default();
    composer.set_widget(shortcut);
    composer.set_top(input);
    composer.set_right(actions);

    let mut chat = TheCanvas::new();
    chat.set_widget(transcript);
    chat.set_top(header);
    chat.set_bottom(composer);
    chat
}

#[cfg(all(test, feature = "native-ui"))]
mod tests {
    use super::*;

    fn connected_account() -> Account {
        Account {
            selected: Some(AccountInfo {
                id: Uuid::new_v4(),
                label: "Test account".into(),
                signed_in: true,
                plan_enabled: true,
                model: Some("test".into()),
            }),
            models: vec![ModelInfo {
                slug: "test".into(),
                display_name: "ChatGPT test model".into(),
            }],
        }
    }

    fn dim(ui: &mut TheUI, id: &str) -> TheDim {
        *ui.get_widget(id).unwrap().dim()
    }

    #[test]
    fn assistant_sidebar_replaces_the_command_status_when_waiting_for_chatgpt() {
        let (sender, receiver) = mpsc::channel();
        let mut pane = AiPane {
            prompt: Some("Build a windmill".into()),
            work: Some(Work {
                receiver,
                cancel: Arc::new(AtomicBool::new(false)),
                kind: WorkKind::Turn,
                stopping: false,
            }),
            ..Default::default()
        };
        sender.send(Update::Command("project.transaction".into())).unwrap();
        assert!(pane.poll());
        assert_eq!(pane.message, "Running project.transaction…");
        sender.send(Update::Publication(Publication::Applied)).unwrap();
        sender.send(Update::WaitingForChatGpt(2)).unwrap();
        assert!(pane.poll());
        assert_eq!(pane.message, "Changes applied. Waiting for ChatGPT…");
    }

    #[test]
    fn assistant_tab_lays_out_account_chat_and_composer() {
        for (width, full_sidebar) in [(1100, true), (260, false)] {
            let mut ui = TheUI::new();
            let mut ctx = TheContext::new(width, 600, 1.);
            ui.init(&mut ctx);
            if full_sidebar {
                Sidebar::new().init_ui(&mut ui, &mut ctx, &mut CreatorContext::default());
                assert!(Sidebar::set_navigation_page(PAGE, &mut ui, &mut ctx));
            } else {
                ui.canvas = canvas();
            }
            ui.canvas.root = true;
            let mut pane = AiPane {
                document: Some(Uuid::new_v4()),
                ..Default::default()
            };
            pane.sync(&mut ui, &mut ctx, false);
            ui.prepare_paint_layout(&mut ctx);
            let chat = dim(&mut ui, TRANSCRIPT);
            let connect = dim(&mut ui, CONNECT);
            let status = dim(&mut ui, STATUS);
            let input = dim(&mut ui, INPUT);
            let send = dim(&mut ui, SEND);
            assert_eq!((status.x, status.width), (chat.x, chat.width));
            assert_eq!(connect.width, chat.width - 24);
            assert_eq!(input.width, chat.width - 24);
            assert!(connect.height >= 32);
            assert!(input.height >= 90);
            assert!(connect.y + connect.height <= status.y);
            assert!(status.y + status.height <= chat.y);
            assert!(chat.y + chat.height <= input.y);
            assert!(input.y + input.height <= send.y);
            assert!(send.x + send.width <= chat.x + chat.width);
            assert!(!ui.get_widget(CONNECT).unwrap().disabled());
            assert!(ui.get_widget(SEND).unwrap().disabled());

            pane.account = connected_account();
            pane.message = "Could not load the model. ".repeat(14);
            pane.remember("Please add a bridge.".into(), "I added the bridge.".into());
            pane.sync(&mut ui, &mut ctx, true);
            ui.prepare_paint_layout(&mut ctx);
            let chat = dim(&mut ui, TRANSCRIPT);
            let models = dim(&mut ui, MODELS);
            let refresh = dim(&mut ui, REFRESH);
            let new_chat = dim(&mut ui, NEW_CHAT);
            let sign_out = dim(&mut ui, SIGN_OUT);
            assert_eq!(ui.get_stack_layout(ACCOUNT_CONTROLS).unwrap().index(), 1);
            assert_eq!(ui.get_text_view(STATUS).unwrap().text(), pane.message);
            assert_eq!(dim(&mut ui, STATUS).width, chat.width);
            assert!(dim(&mut ui, STATUS).height > status.height);
            assert!(models.width >= 40);
            assert!(models.x + models.width <= refresh.x);
            assert!(refresh.x + refresh.width <= new_chat.x);
            assert!(new_chat.x + new_chat.width <= sign_out.x);
            assert!(sign_out.x + sign_out.width <= chat.x + chat.width);
            assert_eq!(
                ui.get_text_view(TRANSCRIPT).unwrap().text(),
                "You\nPlease add a bridge.\n\nChatGPT\nI added the bridge."
            );
        }
    }

    #[test]
    fn assistant_composer_keeps_newlines_and_submits_only_with_the_shortcut() {
        use theframework::platform::{InputEvent, LogicalKey, PhysicalKey};

        let mut ui = TheUI::new();
        let mut ctx = TheContext::new(380, 600, 1.0);
        ui.init(&mut ctx);
        ui.canvas = canvas();
        ui.canvas.root = true;
        let events = ui.add_state_listener("ai-composer-test".into());
        let pane = AiPane {
            document: Some(Uuid::new_v4()),
            account: connected_account(),
            ..Default::default()
        };
        pane.sync(&mut ui, &mut ctx, false);
        ui.prepare_paint_layout(&mut ctx);
        let input = ui.get_widget(INPUT).unwrap();
        ctx.ui.set_focus(input.id());
        input.editor_set_active(true, &mut ctx);
        let enter = InputEvent::Key {
            physical: PhysicalKey::Enter,
            logical: LogicalKey::Other,
            pressed: true,
            repeat: false,
        };
        for event in [
            InputEvent::Text("Add a bridge.".into()),
            enter.clone(),
            InputEvent::Text("Use stone.".into()),
        ] {
            assert!(input.editor_input(&event, &mut ctx).unwrap().input.consumed);
        }
        assert_eq!(
            ui.get_text_area_edit(INPUT).unwrap().text(),
            "Add a bridge.\nUse stone."
        );
        pane.sync_composer(&mut ui, &mut ctx);
        assert!(!ui.get_widget(SEND).unwrap().disabled());
        ui.process_events(&mut ctx);
        assert!(
            events
                .try_iter()
                .all(|event| !matches!(event, TheEvent::Custom(id, _) if id.name == SUBMIT))
        );
        ctx.ui.input_modifiers.super_key = true;
        assert!(
            ui.get_widget(INPUT)
                .unwrap()
                .editor_input(&enter, &mut ctx)
                .unwrap()
                .input
                .consumed
        );
        ui.process_events(&mut ctx);
        assert_eq!(
            events
                .try_iter()
                .filter(|event| matches!(event, TheEvent::Custom(id, _) if id.name == SUBMIT))
                .count(),
            1
        );
        assert_eq!(
            ui.get_text_area_edit(INPUT).unwrap().text(),
            "Add a bridge.\nUse stone."
        );
    }
}
