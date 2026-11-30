//! Scepter tile commands consume only authored, in-project images.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use eldiron_scepter::{
    GridRect, RegionPaintOutline, TileContactSheet, TileCreateFromRgba, TileMetadataPatch,
    TilesetImportBatch, TilesetImportSpec, TilesetListUnimported, TilesetTileMeta,
};
use rusterix::TileRole;
use serde_json::{Value as Json, json};

const IMPORT_PIXELS: usize = 4 * 1024 * 1024;
const IMPORT_CELLS: usize = 128;
const THUMBNAIL_MAX: i32 = 768;

pub(super) fn outline_cells(command: RegionPaintOutline) -> Result<RegionPaintCells, String> {
    let [x, y, width, height] = command.rect;
    if width <= 0 || height <= 0 || i64::from(width) + i64::from(height) > 4097 {
        return Err("Outline dimensions must be positive and fit the paint cell limit".into());
    }
    let right = x
        .checked_add(width - 1)
        .ok_or("Outline x exceeds the grid")?;
    let bottom = y
        .checked_add(height - 1)
        .ok_or("Outline y exceeds the grid")?;
    let count = if width == 1 || height == 1 {
        width.max(height)
    } else {
        2 * (width + height - 2)
    };
    if count > 4096 {
        return Err("At most 4096 cells may be painted at once".into());
    }
    let mut cells = Vec::with_capacity(count as usize);
    for column in x..=right {
        cells.push([column, y]);
        if bottom != y {
            cells.push([column, bottom]);
        }
    }
    if height > 2 {
        for row in y + 1..bottom {
            cells.push([x, row]);
            if right != x {
                cells.push([right, row]);
            }
        }
    }
    Ok(RegionPaintCells {
        region: command.region,
        tile: command.tile,
        cells,
        layer: command.layer,
        select: None,
        replace_existing: None,
    })
}

impl Editor {
    pub(super) fn scepter_tile_contact_sheet(
        &self,
        command: TileContactSheet,
    ) -> Result<Json, String> {
        if !(1..=64).contains(&command.tiles.len()) {
            return Err("A contact sheet requires 1 to 64 tile selectors".into());
        }
        let columns = command.columns.unwrap_or(8).clamp(1, 12) as usize;
        let count = command.tiles.len();
        let rows = count.div_ceil(columns);
        let columns = columns.min(count);
        let cell = 64;
        let mut buffer =
            TheRGBABuffer::new(TheDim::sized(columns as i32 * cell, rows as i32 * cell));
        buffer.fill([40, 42, 46, 255]);
        let mut tiles = Vec::with_capacity(count);
        for (index, selector) in command.tiles.iter().enumerate() {
            let id = self.scepter_resolve_tile_selector(selector)?;
            let tile = &self.documents.project.tiles[&id];
            let x = index % columns;
            let y = index / columns;
            if let Some(texture) = tile
                .textures
                .first()
                .filter(|texture| texture.width != 0 && texture.height != 0)
            {
                let tile = TheRGBABuffer::from(
                    texture.data.clone().into(),
                    texture.width as u32,
                    texture.height as u32,
                );
                let image = thumbnail(&tile, cell - 4);
                buffer.copy_into(
                    x as i32 * cell + (cell - image.dim().width) / 2,
                    y as i32 * cell + (cell - image.dim().height) / 2,
                    &image,
                );
            }
            tiles.push(
                json!({"id":id,"alias":tile.alias,"column":x,"row":y,"frames":tile.textures.len()}),
            );
        }
        Ok(json!({"tiles":tiles,"columns":columns,"rows":rows,"preview":preview_json(&buffer)?}))
    }

    fn scepter_tileset(&self, selector: Option<&str>) -> Result<&shared::tilemap::Tilemap, String> {
        let sources = &self.documents.project.tilemaps;
        let selected = selector.or_else(|| {
            if sources.len() == 1 {
                Some(sources[0].name.as_str())
            } else {
                None
            }
        });
        let Some(selector) = selected else {
            if let ProjectContext::Tilemap(id) = self.server_ctx.shared.pc {
                return self
                    .documents
                    .project
                    .get_tilemap(id)
                    .ok_or("Selected tileset was removed".into());
            }
            return Err("Supply a tileset ID or name, or select one in Creator".into());
        };
        if let Ok(id) = Uuid::parse_str(selector)
            && let Some(source) = self.documents.project.get_tilemap(id)
        {
            return Ok(source);
        }
        let mut matching = sources
            .iter()
            .filter(|source| source.name.eq_ignore_ascii_case(selector));
        match (matching.next(), matching.next()) {
            (Some(source), None) => Ok(source),
            (Some(_), Some(_)) => Err("Tileset name is ambiguous; supply its ID".into()),
            _ => Err("Tileset not found in this project".into()),
        }
    }

    pub(super) fn scepter_tileset_list(&self) -> Json {
        json!({"tilesets": self.documents.project.tilemaps.iter().map(tileset_meta).collect::<Vec<_>>()})
    }

    pub(super) fn scepter_tileset_inspect(&self, selector: Option<&str>) -> Result<Json, String> {
        let source = self.scepter_tileset(selector)?;
        let image = thumbnail(&source.buffer, THUMBNAIL_MAX);
        let imported = source.tiles.iter().take(256).map(|tile| json!({"id":tile.id,"name":tile.name,
            "rectangles":tile.sequence.regions.iter().take(128).map(|r| [r.x,r.y,r.width,r.height]).collect::<Vec<_>>()})).collect::<Vec<_>>();
        let preview = (image.dim().width > 0 && image.dim().height > 0)
            .then(|| preview_json(&image))
            .transpose()?;
        Ok(json!({"tileset":tileset_meta(source),"imported":imported,"preview":preview}))
    }

    pub(super) fn scepter_tileset_grid(&self, selector: &str) -> Result<Json, String> {
        let source = self.scepter_tileset(Some(selector))?;
        let image = source.buffer.dim();
        let candidates = [8, 12, 16, 20, 24, 32, 40, 48, 64, 96, 128]
            .into_iter()
            .filter(|size| {
                image.width >= *size
                    && image.height >= *size
                    && image.width % size == 0
                    && image.height % size == 0
            })
            .map(|size| [size, size])
            .collect::<Vec<_>>();
        Ok(json!({"tileset":tileset_meta(source),"square_candidates":candidates}))
    }

    pub(super) fn scepter_tileset_unimported(
        &self,
        command: TilesetListUnimported,
    ) -> Result<Json, String> {
        let source = self.scepter_tileset(Some(&command.tileset))?;
        let grid = source.grid_dimensions();
        let width = (source.buffer.dim().width / grid.x) as usize;
        let height = (source.buffer.dim().height / grid.y) as usize;
        let count = width * height;
        let start = command.offset.min(count);
        let end = start
            .saturating_add(command.limit.unwrap_or(256).clamp(1, 1024))
            .min(count);
        let gx = grid.x as usize;
        let gy = grid.y as usize;
        let mut covered = vec![false; end - start];
        // Visit only rows intersecting the page, even for large source rectangles.
        if start < end {
            for rect in source.tiles.iter().flat_map(|tile| &tile.sequence.regions) {
                if rect.width == 0 || rect.height == 0 {
                    continue;
                }
                let min_row = (rect.y / gy).max(start / width);
                let max_row =
                    ((rect.y.saturating_add(rect.height - 1)) / gy).min((end - 1) / width);
                let min_col = rect.x / gx;
                let max_col = ((rect.x.saturating_add(rect.width - 1)) / gx).min(width - 1);
                if min_col > max_col {
                    continue;
                }
                for row in min_row..=max_row {
                    let left = (row * width + min_col).max(start);
                    let right = (row * width + max_col + 1).min(end);
                    if left < right {
                        covered[left - start..right - start].fill(true);
                    }
                }
            }
        }
        let cells = (start..end)
            .filter(|i| !covered[i - start])
            .map(|i| [i % width, i / width])
            .collect::<Vec<_>>();
        Ok(
            json!({"tileset":source.id,"offset":start,"next_offset":(end < count).then_some(end),"cells":cells}),
        )
    }

    fn scepter_publish_tiles(&mut self, after: Project, ui: &mut TheUI, ctx: &mut TheContext) {
        let atom = ProjectUndoAtom::TilePickerEdit(
            Box::new(self.documents.project.clone()),
            Box::new(after),
        );
        atom.redo(&mut self.documents.project, ui, ctx, &mut self.server_ctx);
        self.server_ctx.history.write().add_undo(atom, ctx);
        ctx.ui.send(TheEvent::Custom(
            TheId::named("Update Tiles"),
            TheValue::Empty,
        ));
    }

    pub(super) fn scepter_create_bitmap_tile(
        &mut self,
        command: TileCreateFromRgba,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        let width = command.width as usize;
        let height = command.height as usize;
        let pixels = width
            .checked_mul(height)
            .filter(|size| (1..=IMPORT_PIXELS).contains(size))
            .ok_or("Invalid bitmap dimensions")?;
        let bytes = pixels * 4;
        if command.rgba_base64.len() != bytes.div_ceil(3) * 4 {
            return Err("RGBA8 byte length does not match width and height".into());
        }
        let rgba = STANDARD
            .decode(command.rgba_base64)
            .map_err(|_| "Invalid RGBA base64")?;
        if rgba.len() != bytes {
            return Err("RGBA8 byte length does not match width and height".into());
        }
        let mut texture = Texture::new(rgba, width, height);
        texture.generate_normals(true);
        let mut tile = rusterix::Tile::from_texture(texture);
        tile.alias = command.alias.unwrap_or(command.name);
        tile.role = tile_role(command.role.as_deref())?.unwrap_or_default();
        tile.blocking = command.blocking;
        tile.procedural.kind = command.procedural_kind.unwrap_or_default();
        tile.procedural.style = command.procedural_style.unwrap_or_default();
        let id = tile.id;
        let mut after = self.documents.project.clone();
        after.tiles.insert(id, tile);
        after.place_tile_at_picker_selection(id, None);
        self.scepter_publish_tiles(after, ui, ctx);
        Ok(json!({"tile": self.scepter_tile_summary(&id), "undo_steps":1}))
    }

    pub(super) fn scepter_set_tile_metadata(
        &mut self,
        command: TileMetadataPatch,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        let id = self.scepter_resolve_tile_selector(&command.tile)?;
        let role = tile_role(command.role.as_deref())?;
        let mut after = self.documents.project.clone();
        let tile = after.tiles.get_mut(&id).ok_or("Tile no longer exists")?;
        update_metadata(
            tile,
            command.alias,
            role,
            command.blocking,
            command.procedural_kind,
            command.procedural_style,
            command.procedural_weight,
        );
        let changed = tile != &self.documents.project.tiles[&id];
        if changed {
            sync_source_metadata(&mut after, &[id]);
            self.scepter_publish_tiles(after, ui, ctx);
        }
        Ok(json!({"tile": self.scepter_tile_summary(&id), "undo_steps":usize::from(changed)}))
    }

    pub(super) fn scepter_import_tileset(
        &mut self,
        command: TilesetImportBatch,
        ui: &mut TheUI,
        ctx: &mut TheContext,
    ) -> Result<Json, String> {
        let source = self.scepter_tileset(Some(&command.tileset))?;
        let source_id = source.id;
        let mut after = self.documents.project.clone();
        let result = import_batch(&mut after, source_id, command)?;
        self.scepter_publish_tiles(after, ui, ctx);
        Ok(result)
    }
}

fn import_batch(
    project: &mut Project,
    source_id: Uuid,
    command: TilesetImportBatch,
) -> Result<Json, String> {
    if !(1..=IMPORT_CELLS).contains(&command.imports.len()) {
        return Err("Supply 1 to 128 tile import operations".into());
    }
    let source = project.get_tilemap(source_id).ok_or("Tileset removed")?;
    let [gx, gy] = command
        .grid_size
        .unwrap_or(source.grid_dimensions().into_array());
    if gx <= 0 || gy <= 0 || gx > source.buffer.dim().width || gy > source.buffer.dim().height {
        return Err("Grid dimensions must fit the tileset image".into());
    }
    if (source.isometric.is_some() || !source.source_frames.is_empty())
        && [gx, gy] != source.grid_dimensions().into_array()
    {
        return Err("Use the authored grid for an isometric or separate-image tileset".into());
    }
    let columns = source.buffer.dim().width / gx;
    let rows = source.buffer.dim().height / gy;
    let mut pixel_count: usize = 0;
    let mut result = Vec::new();
    for spec in command.imports {
        let (cells, animation, meta, group) = match spec {
            TilesetImportSpec::Tile { cell, meta } => (vec![cell], false, meta, None),
            TilesetImportSpec::Anim { cells, meta } => (cells, true, meta, None),
            TilesetImportSpec::Multi { rect, name, tags } => (
                rectangle_cells(rect, columns, rows)?,
                false,
                None,
                Some((name, tags, rect)),
            ),
        };
        if !(1..=IMPORT_CELLS).contains(&cells.len()) {
            return Err("Supply 1 to 128 grid cells per import".into());
        }
        pixel_count = cells
            .len()
            .checked_mul(gx as usize)
            .and_then(|pixels| pixels.checked_mul(gy as usize))
            .and_then(|pixels| pixel_count.checked_add(pixels))
            .filter(|pixels| *pixels <= IMPORT_PIXELS)
            .ok_or("Tileset batch exceeds the source pixel budget")?;
        let mut regions = Vec::with_capacity(cells.len());
        for [x, y] in cells {
            if !(0..columns).contains(&x) || !(0..rows).contains(&y) {
                return Err(format!("Tileset cell [{x}, {y}] is outside the image"));
            }
            regions.push(TheRGBARegion::new(
                (x * gx) as usize,
                (y * gy) as usize,
                gx as usize,
                gy as usize,
            ));
        }
        let role = tile_role(meta.as_ref().and_then(|meta| meta.role.as_deref()))?;
        let ids = crate::tileset_creation::add_selected(
            project,
            source_id,
            &TheRGBARegionSequence { regions },
            animation,
            role.unwrap_or(TileRole::Nature),
        )?;
        if let Some(meta) = meta {
            apply_import_metadata(project, &ids, role, meta);
        }
        let collection = group.map(|(name, tags, [x, y, w, _])| {
            let mut collection = shared::project::TileCollectionAsset::new(name);
            collection.description = tags.join(", ");
            let id = collection.id;
            project.add_tile_collection(collection);
            let source = project
                .get_tilemap(source_id)
                .expect("Import kept its source");
            let cells = ids
                .iter()
                .enumerate()
                .map(|(index, id)| {
                    let origin = source
                        .tiles
                        .iter()
                        .find(|tile| tile.id == *id)
                        .and_then(|tile| tile.sequence.regions.first());
                    origin
                        .map(|r| Vec2::new(r.x as i32 / gx - x, r.y as i32 / gy - y))
                        .unwrap_or(Vec2::new(index as i32 % w, index as i32 / w))
                })
                .collect::<Vec<_>>();
            for (tile, cell) in ids.iter().zip(cells) {
                let source = rusterix::TileSource::SingleTile(*tile);
                project.add_source_to_collection(&id, source);
                project.set_collection_tile_board_position(&id, source, cell);
            }
            id
        });
        result.push(json!({"tiles":ids,"collection":collection}));
    }
    Ok(json!({"tileset":source_id,"imports":result,"undo_steps":1}))
}

fn rectangle_cells(rect: GridRect, columns: i32, rows: i32) -> Result<Vec<GridPoint>, String> {
    let [x, y, w, h] = rect;
    if x < 0
        || y < 0
        || w <= 0
        || h <= 0
        || x.saturating_add(w) > columns
        || y.saturating_add(h) > rows
        || i64::from(w) * i64::from(h) > IMPORT_CELLS as i64
    {
        return Err(
            "Multi-tile rectangle must fit the source grid and contain at most 128 cells".into(),
        );
    }
    Ok((y..y + h)
        .flat_map(|row| (x..x + w).map(move |column| [column, row]))
        .collect())
}

fn apply_import_metadata(
    project: &mut Project,
    ids: &[Uuid],
    role: Option<TileRole>,
    meta: TilesetTileMeta,
) {
    for id in ids {
        let tile = &mut project.tiles[id];
        update_metadata(
            tile,
            meta.alias.clone(),
            role,
            Some(meta.blocking),
            meta.procedural_kind.clone(),
            meta.procedural_style.clone(),
            meta.procedural_weight,
        );
        tile.gameplay_tags.clone_from(&meta.tags);
    }
    sync_source_metadata(project, ids);
}

fn update_metadata(
    tile: &mut rusterix::Tile,
    alias: Option<String>,
    role: Option<TileRole>,
    blocking: Option<bool>,
    kind: Option<String>,
    style: Option<String>,
    weight: Option<u32>,
) {
    if let Some(alias) = alias {
        tile.alias = alias;
    }
    if let Some(role) = role {
        tile.role = role;
    }
    if let Some(blocking) = blocking {
        tile.blocking = blocking;
    }
    if let Some(kind) = kind {
        tile.procedural.kind = kind;
    }
    if let Some(style) = style {
        tile.procedural.style = style;
    }
    if let Some(weight) = weight {
        tile.procedural.weight = weight;
    }
}

fn sync_source_metadata(project: &mut Project, ids: &[Uuid]) {
    for source in &mut project.tilemaps {
        for entry in &mut source.tiles {
            if ids.contains(&entry.id)
                && let Some(tile) = project.tiles.get(&entry.id)
            {
                entry.name.clone_from(&tile.alias);
                entry.role = tile.role;
                entry.blocking = tile.blocking;
            }
        }
    }
}

fn tile_role(role: Option<&str>) -> Result<Option<TileRole>, String> {
    role.map(|value| {
        let key = Editor::scepter_normalize_match_text(value);
        TileRole::iterator()
            .find(|role| Editor::scepter_normalize_match_text(role.to_string()) == key)
            .ok_or_else(|| format!("Unknown tile role '{value}'"))
    })
    .transpose()
}

fn tileset_meta(source: &shared::tilemap::Tilemap) -> Json {
    let grid = source.grid_dimensions();
    let image = source.buffer.dim();
    json!({"id":source.id,"name":source.name,"width":image.width,"height":image.height,
        "grid_size":grid.into_array(),"columns":image.width / grid.x,"rows":image.height / grid.y,
        "imported_tiles":source.tiles.len(),"source_frames":source.source_frames.len(),"isometric":source.isometric.is_some()})
}

fn thumbnail(buffer: &TheRGBABuffer, limit: i32) -> TheRGBABuffer {
    let size = buffer.dim();
    let longest = size.width.max(size.height);
    if longest <= limit {
        return buffer.clone();
    }
    let scale = f64::from(limit) / f64::from(longest);
    buffer.scaled(
        (f64::from(size.width) * scale).round().max(1.) as i32,
        (f64::from(size.height) * scale).round().max(1.) as i32,
    )
}

fn preview_json(image: &TheRGBABuffer) -> Result<Json, String> {
    let png = image.to_png().map_err(|error| error.to_string())?;
    Ok(
        json!({"width":image.dim().width,"height":image.dim().height,"ready":true,"png_base64":STANDARD.encode(png)}),
    )
}
