use std::collections::HashMap;
use std::sync::Arc;

use egui::{Align2, Color32, FontId, Rect, Sense, Vec2, pos2};
use puffin::{FrameData, FrameView, Reader, ScopeDetails, ScopeId, Stream};

use crate::viz::color::hash_color;

const ROW_H: f32 = 22.0;

pub(super) fn flame_chart<R>(
    ui: &mut egui::Ui,
    view: &FrameView,
    history_len: usize,
    pinned: Option<usize>,
) {
    ui.label(egui::RichText::new("Flame · pinned / latest frame").strong());

    let recent: Vec<Arc<FrameData>> = view.recent_frames().cloned().collect();
    let frame = pick_frame::<R>(&recent, history_len, pinned);
    let Some(frame) = frame else {
        ui.label("(no scopes captured yet)");
        return;
    };
    let names: HashMap<ScopeId, Arc<ScopeDetails>> = view
        .scope_collection()
        .scopes_by_id()
        .iter()
        .map(|(k, v)| (*k, v.clone()))
        .collect();

    let Ok(unpacked) = frame.unpacked();
    let (frame_start, frame_end) = frame.range_ns();
    let frame_dur = (frame_end - frame_start).max(1) as f32;

    let mut blocks: Vec<Block> = Vec::new();
    for stream_info in unpacked.thread_streams.values() {
        collect(
            Reader::from_start(&stream_info.stream),
            &stream_info.stream,
            &names,
            0,
            &mut blocks,
        );
    }
    if blocks.is_empty() {
        ui.label("(no scopes — add #[vor::profile] to a hot fn)");
        return;
    }
    let max_depth = blocks.iter().map(|b| b.depth).max().unwrap_or(0);
    let height = ROW_H * (max_depth as f32 + 1.0);

    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 2.0, Color32::from_gray(20));
    for Block {
        depth,
        name,
        start_ns,
        dur_ns,
    } in &blocks
    {
        let x0 = (*start_ns - frame_start) as f32 / frame_dur;
        let w = *dur_ns as f32 / frame_dur;
        let y = rect.top() + *depth as f32 * ROW_H;
        let block = Rect::from_min_size(
            pos2(rect.left() + x0 * rect.width(), y + 1.0),
            Vec2::new((w * rect.width()).max(1.0), ROW_H - 2.0),
        );
        painter.rect_filled(block, 2.0, hash_color(name));
        if block.width() >= 28.0 {
            painter.text(
                block.left_top() + Vec2::new(4.0, ROW_H * 0.5 - 7.0),
                Align2::LEFT_TOP,
                truncate(name, ((block.width() - 6.0) / 6.5).max(0.0) as usize),
                FontId::monospace(11.0),
                Color32::from_gray(20),
            );
        }
    }
}

struct Block {
    depth: u32,
    name: String,
    start_ns: i64,
    dur_ns: i64,
}

/// Align puffin's ring with the caller's history ring. Both are
/// pushed once per `frame_mark`, so for `pinned = Some(i)`, picking
/// the `i`-th-most-recent puffin frame matches the `i`-th-most-recent
/// history entry.
fn pick_frame<R>(
    frames: &[Arc<FrameData>],
    history_len: usize,
    pinned: Option<usize>,
) -> Option<Arc<FrameData>> {
    let _ = std::marker::PhantomData::<R>;
    match pinned {
        Some(idx) => {
            let from_end = history_len.saturating_sub(idx + 1);
            let puffin_idx = frames.len().checked_sub(from_end + 1)?;
            frames.get(puffin_idx).cloned()
        }
        None => frames.last().cloned(),
    }
}

fn collect(
    reader: Reader<'_>,
    stream: &Stream,
    names: &HashMap<ScopeId, Arc<ScopeDetails>>,
    depth: u32,
    out: &mut Vec<Block>,
) {
    for scope in reader.flatten() {
        let name = match names.get(&scope.id) {
            Some(d) => d.name().to_string(),
            None => format!("scope#{}", scope.id.0.get()),
        };
        out.push(Block {
            depth,
            name,
            start_ns: scope.record.start_ns,
            dur_ns: scope.record.duration_ns,
        });
        if scope.child_begin_position < scope.child_end_position {
            let child = Reader::with_offset(stream, scope.child_begin_position).unwrap();
            collect(child, stream, names, depth + 1, out);
        }
    }
}

fn truncate(s: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        String::new()
    } else if s.len() <= max_chars {
        s.to_string()
    } else {
        s.chars().take(max_chars).collect()
    }
}
