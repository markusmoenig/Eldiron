use crate::prelude::*;
use crate::theui::thewidget::thebuttonchrome::draw_button_chrome;

pub struct TheTraybarButton {
    #[cfg(feature = "text")]
    paint_revision: Uuid,
    id: TheId,
    limiter: TheSizeLimiter,
    state: TheWidgetState,

    is_disabled: bool,

    icon_name: String,
    icon: Option<TheRGBABuffer>,
    icon_offset: Vec2<i32>,

    status: Option<String>,

    text: String,
    text_size: f32,

    dim: TheDim,
    is_dirty: bool,

    custom_color: Option<TheColor>,
    context_menu: Option<TheContextMenu>,

    fixed_size: bool,
    is_toggle: bool,
    primary: bool,
}

impl TheTraybarButton {
    fn primary_colors(&self, theme: &dyn TheTheme, hovered: bool) -> Option<(RGBA, RGBA)> {
        if !self.primary || self.is_disabled {
            return None;
        }
        let mut fill = *theme.color(TraybarButtonClickedBorder);
        let [r, g, b, _] = fill.map(|channel| {
            let value = channel as f32 / 255.;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        });
        let text = if 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.179 {
            [0, 0, 0, 255]
        } else {
            [255, 255, 255, 255]
        };
        if hovered {
            for (channel, foreground) in fill[..3].iter_mut().zip(text) {
                *channel = ((u16::from(*channel) * 9 + u16::from(foreground)) / 10) as u8;
            }
        }
        Some((fill, text))
    }

    fn text_color(&self, theme: &dyn TheTheme, primary: Option<(RGBA, RGBA)>) -> RGBA {
        primary
            .map(|(_, text)| text)
            .or_else(|| self.custom_color.as_ref().map(TheColor::to_u8_array))
            .unwrap_or(*theme.color(SectionbarNormalTextColor))
    }

    fn invalidate_retained_paint(&mut self) {
        self.is_dirty = true;
        #[cfg(feature = "text")]
        {
            self.paint_revision = Uuid::new_v4();
        }
    }
}

impl TheWidget for TheTraybarButton {
    #[cfg(feature = "text")]
    fn retained_paint_revision(&self) -> Option<Uuid> {
        (self.text.len() <= 256).then_some(self.paint_revision)
    }
    #[cfg(feature = "text")]
    fn paint(
        &mut self,
        p: &mut crate::theui::paint::WidgetPainter<'_>,
    ) -> crate::theui::paint::UiPaintResult {
        use crate::paint::{Rect, Sampling};
        use crate::theui::paint::bounds;
        let r = bounds(&self.dim);
        if r.width <= 0. || r.height <= 0. {
            return Ok(());
        }
        let (role, border) = if self.is_disabled {
            (TrayButtonDisabled, TraybarButtonDisabledBorder)
        } else if self.state == TheWidgetState::Clicked || self.state == TheWidgetState::Selected {
            (TrayButtonPressed, TraybarButtonClickedBorder)
        } else if self.id.equals(&p.ui.hover) {
            (TrayButtonHover, TraybarButtonHoverBorder)
        } else {
            (TrayButtonNormal, TraybarButtonNormalBorder)
        };
        let radius = p.theme.metric(ControlCornerRadius);
        let border = if self.is_disabled {
            *p.theme.color_disabled(border)
        } else {
            *p.theme.color(border)
        };
        let primary = self.primary_colors(p.theme, self.id.equals(&p.ui.hover));
        p.list.rect(r, radius, crate::theui::paint::rgba(border));
        let inner = Rect::new(
            r.x + 1.,
            r.y + 1.,
            (r.width - 2.).max(0.),
            (r.height - 2.).max(0.),
        );
        if let Some((fill, _)) = primary {
            p.list.rect(
                inner,
                (radius - 1.).max(0.),
                crate::theui::paint::rgba(fill),
            );
        } else {
            p.theme_fill(inner, (radius - 1.).max(0.), role);
        }
        let size = self
            .icon
            .as_ref()
            .map(|v| (v.pixel_width(), v.pixel_height()))
            .or_else(|| {
                p.ui.icon(&self.icon_name)
                    .map(|v| (v.pixel_width(), v.pixel_height()))
            });
        if let Some((w, h)) = size
            && w > 0
            && h > 0
        {
            let scale = ((r.width - 4.) / w as f32)
                .min((r.height - 4.) / h as f32)
                .min(1.)
                .max(0.);
            let (w, h) = (w as f32 * scale, h as f32 * scale);
            let target = Rect::new(
                r.x + (r.width - w) * 0.5 + self.icon_offset.x as f32,
                r.y + (r.height - h) * 0.5 + self.icon_offset.y as f32,
                w,
                h,
            );
            if let Some(icon) = &self.icon {
                p.image(
                    &format!("button:{}", self.id.uuid),
                    icon,
                    target,
                    self.is_dirty,
                    Sampling::Linear,
                )?;
            } else {
                p.icon(&self.icon_name, target)?;
            }
        }
        let color = self.text_color(p.theme, primary);
        if self.is_disabled {
            p.list.ops.push(crate::paint::PaintOp::PushOpacity(0.5));
        }
        p.label(
            inner,
            &self.text,
            self.text_size,
            color,
            TheHorizontalAlign::Center,
            TheVerticalAlign::Center,
        );
        if self.is_disabled {
            p.list.ops.push(crate::paint::PaintOp::PopOpacity);
        }
        self.is_dirty = false;
        Ok(())
    }

    fn new(id: TheId) -> Self
    where
        Self: Sized,
    {
        let mut limiter = TheSizeLimiter::new();
        limiter.set_max_size(Vec2::new(20, 20));

        Self {
            #[cfg(feature = "text")]
            paint_revision: Uuid::new_v4(),
            id,
            limiter,
            state: TheWidgetState::None,

            icon_name: "".to_string(),
            icon_offset: Vec2::new(0, 0),
            icon: None,

            status: None,

            text: "".to_string(),
            text_size: 13.0,

            dim: TheDim::zero(),
            is_dirty: false,
            is_disabled: false,

            custom_color: None,
            context_menu: None,
            fixed_size: false,
            is_toggle: false,
            primary: false,
        }
    }

    fn id(&self) -> &TheId {
        &self.id
    }

    fn status_text(&self) -> Option<String> {
        self.status.clone()
    }

    /// Sets the status text for the widget.
    fn set_status_text(&mut self, text: &str) {
        self.status = Some(text.to_string());
    }

    fn set_context_menu(&mut self, menu: Option<TheContextMenu>) {
        self.context_menu = menu;
    }

    #[allow(clippy::single_match)]
    fn on_event(&mut self, event: &TheEvent, ctx: &mut TheContext) -> bool {
        if self.is_disabled {
            return false;
        }
        let mut redraw = false;
        //println!("event ({}): {:?}", self.id.name, event);
        match event {
            TheEvent::MouseDown(_coord) => {
                if self.is_toggle {
                    self.state = if self.state == TheWidgetState::Selected {
                        TheWidgetState::None
                    } else {
                        TheWidgetState::Selected
                    };
                    ctx.ui.set_focus(self.id());
                    ctx.ui.send_widget_state_changed(self.id(), self.state);
                    ctx.ui.send_widget_value_changed(
                        self.id(),
                        TheValue::Bool(self.state == TheWidgetState::Selected),
                    );
                } else if self.state != TheWidgetState::Clicked {
                    //self.state = TheWidgetState::Clicked;
                    ctx.ui.set_focus(self.id());
                    ctx.ui
                        .send_widget_state_changed(self.id(), TheWidgetState::Clicked);
                }

                if let Some(context_menu) = &self.context_menu {
                    ctx.ui.send(TheEvent::ShowContextMenu(
                        self.id().clone(),
                        Vec2::new(self.dim.x, self.dim.y + self.dim.height),
                        context_menu.clone(),
                    ));

                    ctx.ui.clear_focus();
                    ctx.ui.clear_hover();
                }

                self.is_dirty = true;
                redraw = true;
            }
            TheEvent::Hover(_coord) => {
                if self.state != TheWidgetState::Clicked && !self.id().equals(&ctx.ui.hover) {
                    self.is_dirty = true;
                    ctx.ui.set_hover(self.id());
                    redraw = true;
                }
            }
            TheEvent::MouseUp(_coord) => {
                if !self.is_toggle && self.state == TheWidgetState::Clicked {
                    self.state = TheWidgetState::None;
                    ctx.ui.clear_focus();
                }
                self.is_dirty = true;
                redraw = true;
            }
            _ => {}
        }
        redraw
    }

    fn dim(&self) -> &TheDim {
        &self.dim
    }

    fn dim_mut(&mut self) -> &mut TheDim {
        &mut self.dim
    }

    fn set_dim(&mut self, dim: TheDim, _ctx: &mut TheContext) {
        if self.dim != dim {
            self.dim = dim;
            self.is_dirty = true;
        }
    }

    fn disabled(&self) -> bool {
        self.is_disabled
    }

    fn set_disabled(&mut self, disabled: bool) {
        if disabled != self.is_disabled {
            self.is_disabled = disabled;
            self.is_dirty = true;
            self.state = TheWidgetState::None;
        }
    }

    fn limiter(&self) -> &TheSizeLimiter {
        &self.limiter
    }

    fn limiter_mut(&mut self) -> &mut TheSizeLimiter {
        &mut self.limiter
    }

    fn needs_redraw(&mut self) -> bool {
        self.is_dirty
    }

    fn set_needs_redraw(&mut self, redraw: bool) {
        self.is_dirty = redraw;
    }

    fn state(&self) -> TheWidgetState {
        self.state
    }

    fn set_state(&mut self, state: TheWidgetState) {
        if self.state != state {
            self.state = state;
            self.is_dirty = true;
        }
    }

    fn supports_hover(&mut self) -> bool {
        true
    }

    fn calculate_size(&mut self, ctx: &mut TheContext) {
        if !self.text.is_empty() && !self.fixed_size {
            let size = ctx.measure_text(
                &self.text,
                &TheFontSettings {
                    size: self.text_size,
                    ..Default::default()
                },
            );
            self.limiter_mut()
                .set_max_width((size.0 as f32).ceil() as i32 + 15);
        }
    }

    fn draw(
        &mut self,
        buffer: &mut TheRGBABuffer,
        style: &mut Box<dyn TheStyle>,
        ctx: &mut TheContext,
    ) {
        let stride = buffer.stride();
        let mut shrinker: TheDimShrinker = TheDimShrinker::zero();

        if !self.dim().is_valid() {
            return;
        }

        let (paint_role, border_role) = if self.is_disabled {
            (TrayButtonDisabled, TraybarButtonDisabledBorder)
        } else if self.state == TheWidgetState::Clicked || self.state == TheWidgetState::Selected {
            (TrayButtonPressed, TraybarButtonClickedBorder)
        } else if self.id().equals(&ctx.ui.hover) {
            (TrayButtonHover, TraybarButtonHoverBorder)
        } else {
            (TrayButtonNormal, TraybarButtonNormalBorder)
        };
        let border = if self.is_disabled {
            *style.theme().color_disabled(border_role)
        } else {
            *style.theme().color(border_role)
        };
        let bounds = ThePixelRect::new(
            self.dim.buffer_x,
            self.dim.buffer_y,
            self.dim.width,
            self.dim.height,
        );
        let primary = self.primary_colors(style.theme().as_ref(), self.id.equals(&ctx.ui.hover));
        draw_button_chrome(
            buffer,
            bounds,
            paint_role,
            border,
            primary.map(|(fill, _)| fill),
            style,
            ctx,
        );
        shrinker.shrink(1);

        let icon = self.icon.as_ref().or_else(|| ctx.ui.icon(&self.icon_name));
        if let Some(icon) = icon {
            let utuple = self.dim.to_buffer_shrunk_utuple(&shrinker);
            let source_size = (
                icon.dim().width.max(0) as usize,
                icon.dim().height.max(0) as usize,
            );
            if source_size.0 == 0 || source_size.1 == 0 || utuple.2 == 0 || utuple.3 == 0 {
                self.is_dirty = false;
                return;
            }

            // Tray icons are theme assets and may be supplied at a larger
            // resolution. Fit them into the button instead of allowing usize
            // subtraction to wrap when centering an oversized image.
            let scale = (utuple.2 as f32 / source_size.0 as f32)
                .min(utuple.3 as f32 / source_size.1 as f32)
                .min(1.0);
            let target_size = (
                ((source_size.0 as f32 * scale).floor() as usize).max(1),
                ((source_size.1 as f32 * scale).floor() as usize).max(1),
            );
            let x = ((utuple.0 + (utuple.2 - target_size.0) / 2) as i64
                + self.icon_offset.x as i64)
                .clamp(
                    utuple.0 as i64,
                    (utuple.0 + utuple.2 - target_size.0) as i64,
                );
            let y = ((utuple.1 + (utuple.3 - target_size.1) / 2) as i64
                + self.icon_offset.y as i64)
                .clamp(
                    utuple.1 as i64,
                    (utuple.1 + utuple.3 - target_size.1) as i64,
                );
            let r = (x as usize, y as usize, target_size.0, target_size.1);
            if target_size == source_size {
                ctx.draw
                    .blend_slice(buffer.draw_target(), icon.pixels(), &r, stride);
            } else {
                ctx.draw.blend_scale_chunk(
                    buffer.draw_target(),
                    &r,
                    stride,
                    icon.pixels(),
                    &source_size,
                );
            }
        }

        if !self.text.is_empty() {
            let color = self.text_color(style.theme().as_ref(), primary);
            ctx.draw.text_rect_blend(
                buffer.draw_target(),
                &self.dim.to_buffer_shrunk_utuple(&shrinker),
                stride,
                &self.text,
                TheFontSettings {
                    size: self.text_size,
                    ..Default::default()
                },
                &color,
                TheHorizontalAlign::Center,
                TheVerticalAlign::Center,
            );
        }

        self.is_dirty = false;
    }

    fn set_value(&mut self, value: TheValue) {
        if let TheValue::Text(text) = value {
            self.set_text(text);
        }
    }

    fn as_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

pub trait TheTraybarButtonTrait {
    fn set_icon_name(&mut self, text: String);
    fn set_icon_offset(&mut self, offset: Vec2<i32>);
    fn set_text(&mut self, text: String);
    fn set_icon(&mut self, icon: TheRGBABuffer);
    fn set_fixed_size(&mut self, fixed_size: bool);
    fn set_is_toggle(&mut self, is_toggle: bool);
    fn set_custom_color(&mut self, color: Option<TheColor>);
    fn set_primary(&mut self, primary: bool);
}

impl TheTraybarButtonTrait for TheTraybarButton {
    fn set_icon_name(&mut self, text: String) {
        if self.icon_name == text {
            return;
        }
        self.invalidate_retained_paint();
        self.icon_name = text;
    }
    fn set_icon(&mut self, icon: TheRGBABuffer) {
        if self.icon.as_ref() == Some(&icon) {
            return;
        }
        self.invalidate_retained_paint();
        self.icon = Some(icon);
    }
    fn set_icon_offset(&mut self, offset: Vec2<i32>) {
        if self.icon_offset == offset {
            return;
        }
        self.invalidate_retained_paint();
        self.icon_offset = offset;
    }
    fn set_text(&mut self, text: String) {
        if self.text == text {
            return;
        }
        self.invalidate_retained_paint();
        self.text = text;
    }
    fn set_fixed_size(&mut self, fixed_size: bool) {
        if self.fixed_size == fixed_size {
            return;
        }
        self.invalidate_retained_paint();
        self.fixed_size = fixed_size;
    }
    fn set_is_toggle(&mut self, is_toggle: bool) {
        if self.is_toggle == is_toggle {
            return;
        }
        self.invalidate_retained_paint();
        self.is_toggle = is_toggle;
    }
    fn set_primary(&mut self, primary: bool) {
        if self.primary != primary {
            self.primary = primary;
            self.invalidate_retained_paint();
        }
    }

    fn set_custom_color(&mut self, color: Option<TheColor>) {
        if self.custom_color == color {
            return;
        }
        self.invalidate_retained_paint();
        self.custom_color = color;
    }
}
