//! A frame for the meters alone: when nothing but the meters changed since egui's last pass,
//! the window paints the faders again over that pass's tessellation and skips the pass.
//!
//! **What is kept** ([`Kept::from_pass`]). Every pass, the window keeps what it drew: egui's
//! shapes, tessellated a run at a time, so each fader's shapes are a run of their own and
//! the primitives either side are the console as it was. [`crate::fader`] paints each fader
//! between two markers (a `Shape::Noop` whose clip rect no shape has, [`mark`]) and records it
//! as painted ([`Painted`]); the markers find its shapes in egui's output, in its paint order,
//! whatever egui painted after it (a popover, the browser, a menu, a toast, a dragged insert)
//! still after it. They draw nothing: egui's tessellator skips a clip rect with no area, so
//! the look gate's capture is the same with them.
//!
//! **A frame of the meters alone** ([`Kept::meters`]) paints each fader whose bars moved
//! again, with the kit's own painter ([`fader::paint`], the `paint_meter_fader` the kit's
//! `meter_fader` paints with), tessellates it, and puts its primitives in the place of the
//! old. Nothing else is tessellated, and egui does not run.
//!
//! **When** ([`Kept::holds`]). Only while the kept pass can be shown to be what a new pass
//! would draw but for the meters:
//!
//! - the pass found every fader between its markers and painted each again, from what was
//!   recorded and the same bars, to exactly its own shapes (else the record is not the
//!   paint, and every frame is a pass);
//! - egui asked for no repaint (a tooltip's delay, an animation, a text cursor, a toast's
//!   time) and it was not one of the first two passes, which lay out the panels;
//! - the frame's input has no event, no file hovered or dropped, and the same screen, scale,
//!   focus, theme and viewport facts as the pass's;
//! - the host's stats are the ones the header drew (the DSP load moves four times a second,
//!   with no event);
//! - and nothing else happened since the pass: the window drops what it kept
//!   (`Running::changed` in `app.rs`) when the host reported anything, a control request was
//!   served, a window event reached egui, the window was shown, hidden or resized, or the
//!   pass's gestures asked anything.
//!
//! Anything it cannot show unchanged is a full pass.

use std::ops::Range;
use std::time::Duration;

use egui::epaint::{ClippedPrimitive, ClippedShape};
use egui::{
    Context, LayerId, Painter, RawInput, Rect, SafeAreaInsets, Shape, Theme, Ui, ViewportId,
    ViewportIdMap, ViewportInfo, pos2,
};
use vixmix_host::StatsFrame;
use vixmix_model::{MAX_CHANNELS, MixId, Setup};

use crate::fader::{self, Painted, Target};
use crate::meters::{Meters, Pair};

/// Marks where fader `index`'s shapes start (`end` false) or end in the paint list of `ui`'s
/// layer. The mark draws nothing.
pub fn mark(ui: &Ui, index: usize, end: bool) {
    let clip = marker(index, end);
    ui.ctx().graphics_mut(|graphics| {
        graphics.entry(ui.layer_id()).add(clip, Shape::Noop);
    });
}

/// A marker's clip rect: no area (so the tessellator skips it), and no rect a painter makes.
fn marker(index: usize, end: bool) -> Rect {
    Rect {
        min: pos2(f32::INFINITY, index as f32),
        max: pos2(f32::NEG_INFINITY, if end { 1.0 } else { 0.0 }),
    }
}

/// Which fader and whether its end, if `shape` is a marker.
fn read_marker(shape: &ClippedShape) -> Option<(usize, bool)> {
    let Shape::Noop = shape.shape else {
        return None;
    };
    let clip = shape.clip_rect;
    if clip.min.x != f32::INFINITY || clip.max.x != f32::NEG_INFINITY {
        return None;
    }
    let end = if clip.max.y == 0.0 {
        false
    } else if clip.max.y == 1.0 {
        true
    } else {
        return None;
    };
    let index = clip.min.y;
    (index >= 0.0 && index.fract() == 0.0).then_some((index as usize, end))
}

/// Which bars a fader shows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Bars {
    Send(usize, MixId),
    Mix(MixId),
}

impl Bars {
    /// The bars `target` shows with `setup`, as the console hands them out: a channel's by
    /// its place in the setup.
    fn of(target: Target, setup: &Setup) -> Option<Bars> {
        match target {
            Target::Send { ch, mix } => setup
                .channels
                .iter()
                .position(|c| c.id == ch)
                .filter(|index| *index < MAX_CHANNELS)
                .map(|index| Bars::Send(index, mix)),
            Target::Level(mix) => Some(Bars::Mix(mix)),
        }
    }

    fn of_meters(self, meters: &Meters) -> &Pair {
        match self {
            Bars::Send(index, mix) => meters.send(index, mix),
            Bars::Mix(mix) => meters.mix(mix),
        }
    }
}

/// What a bar draws from: its level and its peak-hold line.
fn drawn(bars: &Pair) -> [f32; 4] {
    [bars[0].level, bars[0].peak, bars[1].level, bars[1].peak]
}

/// The facts of a frame's input that egui draws from, all but its time and its events.
#[derive(Clone, Debug, PartialEq)]
struct Facts {
    viewport_id: ViewportId,
    viewports: ViewportIdMap<ViewportInfo>,
    safe_area_insets: Option<SafeAreaInsets>,
    screen_rect: Option<Rect>,
    max_texture_side: Option<usize>,
    focused: bool,
    system_theme: Option<Theme>,
}

impl Facts {
    fn of(input: &RawInput) -> Facts {
        Facts {
            viewport_id: input.viewport_id,
            viewports: input.viewports.clone(),
            safe_area_insets: input.safe_area_insets,
            screen_rect: input.screen_rect,
            max_texture_side: input.max_texture_side,
            focused: input.focused,
            system_theme: input.system_theme,
        }
    }
}

/// Whether `input` holds nothing for egui to act on: no event, no file hovered or dropped.
fn quiet(input: &RawInput) -> bool {
    input.events.is_empty() && input.hovered_files.is_empty() && input.dropped_files.is_empty()
}

/// What a pass drew from, besides its shapes.
pub struct Pass<'a> {
    /// The frame's input, before egui took it.
    pub input: &'a RawInput,
    /// Every fader as the pass painted it ([`crate::shell::Shell::painted`]).
    pub painted: &'a [Painted],
    /// The header's numbers as the pass drew them ([`crate::shell::Shell::stats`]).
    pub stats: StatsFrame,
    /// egui's repaint delay for the window (`Duration::MAX` for none); `None` when its output
    /// had nothing for the window.
    pub repaint: Option<Duration>,
    pub pixels_per_point: f32,
    /// How many passes the window has run, this one included.
    pub passes: u64,
}

/// One fader's run of primitives in what is kept.
#[derive(Clone, Debug)]
struct Run {
    range: Range<usize>,
    painted: Painted,
    bars: Bars,
    /// The clip rect its shapes were painted in.
    clip: Rect,
    /// The bars it was last painted with.
    drawn: [f32; 4],
}

/// The last pass, kept: its tessellation, where each fader's primitives are in it, and what
/// it drew from.
pub struct Kept {
    primitives: Vec<ClippedPrimitive>,
    runs: Vec<Run>,
    facts: Facts,
    stats: StatsFrame,
    pixels_per_point: f32,
    /// Why a frame of the meters alone may not follow; `None` when one may.
    not: Option<&'static str>,
}

impl Kept {
    /// Keeps a pass: `shapes` (egui's output) tessellated a run at a time with `ctx`, each
    /// fader's run found between its markers and checked against a paint of it again on
    /// `scratch` with `meters` and `setup` as they were drawn.
    pub fn from_pass(
        ctx: &Context,
        scratch: &Context,
        shapes: Vec<ClippedShape>,
        pass: &Pass<'_>,
        meters: &Meters,
        setup: &Setup,
    ) -> Kept {
        // The markers out, and where each was.
        let mut marks = Vec::with_capacity(2 * pass.painted.len());
        let mut flat = Vec::with_capacity(shapes.len());
        for shape in shapes {
            match read_marker(&shape) {
                Some((index, end)) => marks.push((flat.len(), index, end)),
                None => flat.push(shape),
            }
        }
        let mut kept = Kept {
            primitives: Vec::new(),
            runs: Vec::with_capacity(pass.painted.len()),
            facts: Facts::of(pass.input),
            stats: pass.stats,
            pixels_per_point: pass.pixels_per_point,
            not: None,
        };
        let spans = match spans(&marks, pass.painted.len()) {
            Some(spans) => spans,
            None => {
                kept.primitives = ctx.tessellate(flat, pass.pixels_per_point);
                kept.not = Some("the faders' markers are not where they were painted");
                return kept;
            }
        };
        let mut not = match pass.repaint {
            Some(Duration::MAX) if pass.passes >= 2 => None,
            Some(Duration::MAX) => Some("egui lays out its panels over the first two passes"),
            Some(_) => Some("egui asked for a repaint"),
            None => Some("egui said nothing of a repaint for the window"),
        };
        // Each fader painted again from its record must be its own shapes exactly.
        let mut runs = Vec::with_capacity(spans.len());
        for (span, painted) in spans.iter().zip(pass.painted) {
            let shapes = &flat[span.clone()];
            let clip = shapes.first().map_or(Rect::NOTHING, |s| s.clip_rect);
            let bars = Bars::of(painted.target, setup);
            let same = shapes.iter().all(|s| s.clip_rect == clip)
                && bars.is_some_and(|bars| {
                    repaint(scratch, painted, bars.of_meters(meters), clip) == shapes
                });
            if !same {
                not = not.or(Some("a fader painted again is not what the pass painted"));
            }
            runs.push((span.clone(), *painted, bars, clip));
        }
        kept.not = not;
        // Tessellated a run at a time: the console between the faders, and each fader.
        let mut shapes = flat.into_iter();
        let mut at = 0;
        for (span, painted, bars, clip) in runs {
            let before: Vec<ClippedShape> = shapes.by_ref().take(span.start - at).collect();
            kept.primitives
                .extend(ctx.tessellate(before, pass.pixels_per_point));
            let own: Vec<ClippedShape> = shapes.by_ref().take(span.len()).collect();
            let start = kept.primitives.len();
            kept.primitives
                .extend(ctx.tessellate(own, pass.pixels_per_point));
            at = span.end;
            if let Some(bars) = bars {
                kept.runs.push(Run {
                    range: start..kept.primitives.len(),
                    painted,
                    bars,
                    clip,
                    drawn: drawn(bars.of_meters(meters)),
                });
            }
        }
        kept.primitives
            .extend(ctx.tessellate(shapes.collect(), pass.pixels_per_point));
        kept
    }

    /// Whether a frame with `input`, and the host's `stats`, may be one of the meters alone.
    pub fn holds(&self, input: &RawInput, stats: StatsFrame) -> bool {
        self.not.is_none() && quiet(input) && stats == self.stats && Facts::of(input) == self.facts
    }

    /// Why a frame of the meters alone may not follow this pass, whatever its input; `None`
    /// when one may.
    pub fn why_not(&self) -> Option<&'static str> {
        self.not
    }

    /// No frame of the meters alone follows: something besides the meters changed.
    pub fn forget(&mut self) {
        self.not = Some("something besides the meters changed");
    }

    /// A frame of the meters alone: each fader whose bars moved painted again with `meters`
    /// on `scratch` and tessellated with `ctx`, in its place.
    pub fn meters(&mut self, ctx: &Context, scratch: &Context, meters: &Meters) {
        let mut shift = 0isize;
        for run in &mut self.runs {
            let start = run.range.start.saturating_add_signed(shift);
            let range = start..start + run.range.len();
            let bars = run.bars.of_meters(meters);
            let now = drawn(bars);
            if now == run.drawn {
                run.range = range;
                continue;
            }
            let shapes = repaint(scratch, &run.painted, bars, run.clip);
            let primitives = ctx.tessellate(shapes, self.pixels_per_point);
            let len = primitives.len();
            self.primitives.splice(range.clone(), primitives);
            shift += len as isize - range.len() as isize;
            run.range = start..start + len;
            run.drawn = now;
        }
    }

    /// What to draw: the pass's tessellation, with the faders painted since.
    pub fn primitives(&self) -> &[ClippedPrimitive] {
        &self.primitives
    }

    pub fn pixels_per_point(&self) -> f32 {
        self.pixels_per_point
    }
}

/// Each fader's shapes, from the markers (`(where in the shapes, fader, end)`), when every one
/// of `faders` starts and ends once, in the order painted, with nothing between.
fn spans(marks: &[(usize, usize, bool)], faders: usize) -> Option<Vec<Range<usize>>> {
    if marks.len() != 2 * faders {
        return None;
    }
    marks
        .chunks(2)
        .enumerate()
        .map(|(index, pair)| match pair {
            [(from, a, false), (to, b, true)] if *a == index && *b == index => Some(*from..*to),
            _ => None,
        })
        .collect()
}

/// `painted` painted again with `bars` in `clip`, on `scratch`: the shapes, in order.
fn repaint(scratch: &Context, painted: &Painted, bars: &Pair, clip: Rect) -> Vec<ClippedShape> {
    let layer = LayerId::background();
    let painter = Painter::new(scratch.clone(), layer, clip);
    fader::paint(&painter, painted, bars);
    scratch.graphics_mut(|graphics| {
        let list = std::mem::take(graphics.entry(layer));
        list.all_entries().cloned().collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::epaint::Primitive;
    use egui::{Event, Modifiers, PointerButton, Pos2};
    use vixmix_host::Host;
    use vixmix_host::{ChannelLevels, MeterFrame, Stereo};
    use vixmix_model::Strip;

    use crate::console::Anchor;
    use crate::meters::FRAME_MS;
    use crate::popover::Popover;
    use crate::test_support::Harness;
    use crate::theme::pop;

    /// The faders on the example console: six channels' two sends and the two mixes.
    const FADERS: usize = 6 * 2 + 2;

    /// A pass of `h` with nothing happening, kept as the window keeps it.
    fn pass(h: &mut Harness, scratch: &Context, passes: u64) -> Kept {
        let (input, output) = h.quiet_frame();
        let repaint = output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|v| v.repaint_delay);
        Kept::from_pass(
            &h.ctx,
            scratch,
            output.shapes,
            &Pass {
                input: &input,
                painted: &h.shell.painted,
                stats: h.shell.stats,
                repaint,
                pixels_per_point: output.pixels_per_point,
                passes,
            },
            &h.shell.meters,
            h.host.setup(),
        )
    }

    /// Every meter at `amplitude(bar)`, the bars numbered left then right, send by send, then
    /// Monitor's and Master's.
    fn levels(amplitude: impl Fn(usize) -> f32) -> MeterFrame {
        let stereo = |bar: usize| Stereo {
            left: amplitude(bar),
            right: amplitude(bar + 1),
        };
        let mut frame = MeterFrame::default();
        for (index, channel) in frame.channels.iter_mut().enumerate() {
            *channel = ChannelLevels {
                monitor: stereo(4 * index),
                master: stereo(4 * index + 2),
            };
        }
        frame.monitor = stereo(4 * MAX_CHANNELS);
        frame.master = stereo(4 * MAX_CHANNELS + 2);
        frame
    }

    /// The meters through a run of states: silence, levels across the travel, unity, clipping
    /// past the top, then quiet while the peaks hold and fall, and half clipping, half silent.
    /// Each with the time it is read at.
    fn states() -> Vec<(MeterFrame, f64)> {
        let bars = 4 * MAX_CHANNELS + 4;
        let mut states = vec![
            (levels(|_| 0.0), 0.0),
            (levels(|bar| 1.6 * bar as f32 / bars as f32), FRAME_MS),
            (levels(|_| 1.0), 2.0 * FRAME_MS),
            (levels(|_| 4.0), 3.0 * FRAME_MS),
        ];
        // The peaks held at the top 900 ms, then falling a step a frame.
        for frame in 0..3 {
            let at = 3.0 * FRAME_MS + 1000.0 + f64::from(frame) * FRAME_MS;
            states.push((levels(|bar| 0.01 * (bar % 5) as f32), at));
        }
        states.push((
            levels(|bar| if bar % 2 == 0 { 3.0 } else { 0.0 }),
            3.0 * FRAME_MS + 1100.0,
        ));
        states
    }

    /// The two tessellations exactly the same: each primitive's clip rect and mesh.
    fn assert_same(short: &[ClippedPrimitive], pass: &[ClippedPrimitive], state: usize) {
        assert_eq!(short.len(), pass.len(), "state {state}: as many primitives");
        for (index, (a, b)) in short.iter().zip(pass).enumerate() {
            assert_eq!(a.clip_rect, b.clip_rect, "state {state}, primitive {index}");
            match (&a.primitive, &b.primitive) {
                (Primitive::Mesh(a), Primitive::Mesh(b)) => {
                    assert!(
                        a == b,
                        "state {state}, primitive {index}: the meshes differ"
                    );
                }
                _ => panic!("state {state}, primitive {index}: a callback"),
            }
        }
    }

    /// Runs the meters through [`states`]: the frames of the meters alone after the kept pass
    /// against a pass at each state; answers the kept pass, painted to the last state.
    fn both_paths_through_the_states(h: &mut Harness, scratch: &Context) -> Kept {
        let mut kept = pass(h, scratch, 3);
        let first = kept.primitives().to_vec();
        let mut moved = false;
        for (state, (frame, at)) in states().into_iter().enumerate() {
            h.shell.meters.update(&frame, at);
            kept.meters(&h.ctx, scratch, &h.shell.meters);
            let reference = pass(h, scratch, 3);
            assert_same(kept.primitives(), reference.primitives(), state);
            moved |= kept.primitives().len() != first.len()
                || kept
                    .primitives()
                    .iter()
                    .zip(&first)
                    .any(|(a, b)| a.primitive_mesh() != b.primitive_mesh());
        }
        assert!(moved, "the meters moved, and their frames drew them moving");
        kept
    }

    trait MeshOf {
        fn primitive_mesh(&self) -> Option<&egui::Mesh>;
    }

    impl MeshOf for ClippedPrimitive {
        fn primitive_mesh(&self) -> Option<&egui::Mesh> {
            match &self.primitive {
                Primitive::Mesh(mesh) => Some(mesh),
                Primitive::Callback(_) => None,
            }
        }
    }

    /// The faders (numbered as painted) with something egui painted after their shapes over
    /// their bars.
    fn covered(shapes: &[ClippedShape], painted: &[Painted]) -> Vec<usize> {
        let ends: Vec<(usize, usize)> = shapes
            .iter()
            .enumerate()
            .filter_map(|(at, shape)| match read_marker(shape) {
                Some((fader, true)) => Some((fader, at)),
                _ => None,
            })
            .collect();
        ends.into_iter()
            .filter(|(fader, end)| {
                let bars = fader::bars(&painted[*fader]);
                shapes[end + 1..].iter().any(|later| {
                    let drawn = later
                        .shape
                        .visual_bounding_rect()
                        .intersect(later.clip_rect)
                        .intersect(bars);
                    read_marker(later).is_none() && drawn.is_positive()
                })
            })
            .map(|(fader, _)| fader)
            .collect()
    }

    #[test]
    fn a_frame_of_the_meters_alone_draws_what_a_pass_draws() {
        let mut h = Harness::new();
        let scratch = Context::default();
        h.idle(2);
        let kept = pass(&mut h, &scratch, 3);
        assert_eq!(kept.why_not(), None, "the quiet console may be followed");
        assert_eq!(
            kept.runs.len(),
            FADERS,
            "every fader found between its markers"
        );
        assert!(
            covered(&h.quiet_frame().1.shapes, &h.shell.painted).is_empty(),
            "nothing lies over a meter on the console alone"
        );
        both_paths_through_the_states(&mut h, &scratch);
    }

    #[test]
    fn at_two_pixels_a_point_too() {
        let mut h = Harness::new();
        let scratch = Context::default();
        h.scale = Some(2.0);
        for _ in 0..3 {
            let _ = h.quiet_frame();
        }
        let kept = both_paths_through_the_states(&mut h, &scratch);
        assert_eq!(kept.pixels_per_point(), 2.0);
    }

    #[test]
    fn a_hot_fader_and_a_muted_one_draw_as_a_pass_draws_them() {
        let mut h = Harness::new();
        let scratch = Context::default();
        // The pointer over Master's fader: its line drawn thicker. Music's Master send is
        // the example's muted one.
        let master = h.fader(Target::Level(MixId::Master));
        let _ = h.hover(master.center());
        h.idle(2);
        let kept = pass(&mut h, &scratch, 3);
        assert_eq!(kept.why_not(), None);
        assert!(kept.runs.iter().any(|run| run.painted.hot), "a hot fader");
        assert!(kept.runs.iter().any(|run| run.painted.muted), "a muted one");
        both_paths_through_the_states(&mut h, &scratch);
    }

    #[test]
    fn meters_stay_under_a_popover_over_them() {
        let mut h = Harness::new();
        let scratch = Context::default();
        // The plugin browser from Game's well spreads over the strips beside it.
        let game = Strip::Channel(h.channel(1));
        let add = h.slot(game, 0).center();
        let _ = h.click(add);
        assert!(matches!(h.shell.popover, Some(Popover::Browser(_))));
        h.idle(2);
        let shapes = h.quiet_frame().1.shapes;
        assert!(
            !covered(&shapes, &h.shell.painted).is_empty(),
            "the browser lies over a meter"
        );
        both_paths_through_the_states(&mut h, &scratch);

        // The menu, over Mic's strip.
        let mut h = Harness::new();
        h.shell.popover = Popover::of(Anchor::Menu, h.host.setup());
        h.idle(2);
        both_paths_through_the_states(&mut h, &scratch);
    }

    #[test]
    fn meters_stay_under_an_insert_dragged_over_them() {
        let mut h = Harness::new();
        let scratch = Context::default();
        let mic = Strip::Channel(h.channel(0));
        let from = h.slot(mic, 0).center();
        let over: Pos2 = h.fader(Target::Level(MixId::Master)).center();
        let _ = h.pass(vec![
            Event::PointerMoved(from),
            Event::PointerButton {
                pos: from,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ]);
        let _ = h.hover(over);
        let _ = h.hover(over);
        assert!(h.shell.gestures.insert.as_ref().is_some_and(|d| d.active));
        h.idle(1);
        let shapes = h.quiet_frame().1.shapes;
        assert!(
            !covered(&shapes, &h.shell.painted).is_empty(),
            "the dragged insert lies over Master's meter"
        );
        both_paths_through_the_states(&mut h, &scratch);
    }

    #[test]
    fn a_pass_tessellated_a_run_at_a_time_draws_the_triangles_egui_draws_whole() {
        let mut h = Harness::new();
        let scratch = Context::default();
        h.idle(2);
        let (input, output) = h.quiet_frame();
        let whole = h
            .ctx
            .tessellate(output.shapes.clone(), output.pixels_per_point);
        let without_markers: Vec<ClippedShape> = output
            .shapes
            .iter()
            .filter(|s| read_marker(s).is_none())
            .cloned()
            .collect();
        assert_eq!(
            output.shapes.len() - without_markers.len(),
            2 * FADERS,
            "two markers a fader"
        );
        // The markers draw nothing: the capture's tessellation is the same with them.
        assert_same(
            &h.ctx.tessellate(without_markers, output.pixels_per_point),
            &whole,
            0,
        );
        let kept = Kept::from_pass(
            &h.ctx,
            &scratch,
            output.shapes,
            &Pass {
                input: &input,
                painted: &h.shell.painted,
                stats: h.shell.stats,
                repaint: Some(Duration::MAX),
                pixels_per_point: output.pixels_per_point,
                passes: 3,
            },
            &h.shell.meters,
            h.host.setup(),
        );
        assert!(
            kept.primitives().len() > whole.len(),
            "more, smaller meshes"
        );
        // Every triangle in the same order, with the same clip and texture.
        let triangles = |primitives: &[ClippedPrimitive]| {
            let mut out = Vec::new();
            for primitive in primitives {
                let mesh = primitive.primitive_mesh().expect("a mesh");
                for triangle in mesh.indices.chunks(3) {
                    let corners: Vec<_> = triangle
                        .iter()
                        .map(|i| mesh.vertices[*i as usize])
                        .collect();
                    out.push((primitive.clip_rect, mesh.texture_id, corners));
                }
            }
            out
        };
        assert!(triangles(kept.primitives()) == triangles(&whole));
    }

    #[test]
    fn a_frame_with_input_or_new_numbers_is_a_pass() {
        let mut h = Harness::new();
        let scratch = Context::default();
        h.idle(2);
        let (input, output) = h.quiet_frame();
        let pass_of = |input: &RawInput, stats: StatsFrame, repaint, passes| {
            Kept::from_pass(
                &h.ctx,
                &scratch,
                output.shapes.clone(),
                &Pass {
                    input,
                    painted: &h.shell.painted,
                    stats,
                    repaint,
                    pixels_per_point: output.pixels_per_point,
                    passes,
                },
                &h.shell.meters,
                h.host.setup(),
            )
        };
        let stats = h.shell.stats;
        let kept = pass_of(&input, stats, Some(Duration::MAX), 3);
        let later = RawInput {
            time: Some(input.time.unwrap() + 1.0),
            ..input.clone()
        };
        assert!(kept.holds(&later, stats), "only the time moved");

        let with = |change: &dyn Fn(&mut RawInput)| {
            let mut changed = later.clone();
            change(&mut changed);
            changed
        };
        let refused = [
            ("an event", with(&|i| i.events.push(Event::PointerGone))),
            (
                "a new size",
                with(&|i| {
                    i.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(900.0, 500.0)))
                }),
            ),
            (
                "a new scale",
                with(&|i| {
                    i.viewports
                        .entry(ViewportId::ROOT)
                        .or_default()
                        .native_pixels_per_point = Some(1.5);
                }),
            ),
            ("the focus", with(&|i| i.focused = !i.focused)),
            ("a theme", with(&|i| i.system_theme = Some(Theme::Light))),
            (
                "a file hovered",
                with(&|i| i.hovered_files.push(egui::HoveredFile::default())),
            ),
        ];
        for (what, input) in &refused {
            assert!(!kept.holds(input, stats), "{what} makes a pass");
        }
        // The header's numbers, which move with no event.
        for moved in [
            StatsFrame {
                dsp_load: stats.dsp_load + 0.01,
                ..stats
            },
            StatsFrame {
                dsp_peak: stats.dsp_peak + 0.01,
                ..stats
            },
            StatsFrame {
                quantum: 512,
                ..stats
            },
            StatsFrame {
                xruns: stats.xruns + 1,
                ..stats
            },
        ] {
            assert!(!kept.holds(&later, moved), "{moved:?} makes a pass");
        }

        // egui asking for a repaint, the first passes, and anything forgotten.
        for (repaint, passes) in [
            (Some(Duration::ZERO), 3),
            (Some(Duration::from_millis(500)), 3),
            (None, 3),
            (Some(Duration::MAX), 1),
        ] {
            let kept = pass_of(&input, stats, repaint, passes);
            assert!(
                kept.why_not().is_some(),
                "{repaint:?} after {passes} passes"
            );
            assert!(!kept.holds(&later, stats));
        }
        let mut forgotten = pass_of(&input, stats, Some(Duration::MAX), 3);
        forgotten.forget();
        assert!(!forgotten.holds(&later, stats));
    }

    #[test]
    fn a_toast_or_an_open_search_field_asks_egui_for_repaints_so_every_frame_is_a_pass() {
        let mut h = Harness::new();
        let scratch = Context::default();
        h.shell
            .toasts
            .show("Something to say".to_string(), None, 1.0, pop::TOAST_HOST_S);
        h.idle(2);
        assert_eq!(
            pass(&mut h, &scratch, 3).why_not(),
            Some("egui asked for a repaint")
        );

        let mut h = Harness::new();
        let game = Strip::Channel(h.channel(1));
        let add = h.slot(game, 0).center();
        let _ = h.click(add);
        h.idle(2);
        assert_eq!(
            pass(&mut h, &scratch, 3).why_not(),
            Some("egui asked for a repaint")
        );
    }

    #[test]
    fn a_fader_whose_record_is_not_its_paint_makes_every_frame_a_pass() {
        let mut h = Harness::new();
        let scratch = Context::default();
        h.idle(2);
        let (input, output) = h.quiet_frame();
        let pass_with = |painted: &[Painted], shapes: Vec<ClippedShape>| {
            Kept::from_pass(
                &h.ctx,
                &scratch,
                shapes,
                &Pass {
                    input: &input,
                    painted,
                    stats: h.shell.stats,
                    repaint: Some(Duration::MAX),
                    pixels_per_point: output.pixels_per_point,
                    passes: 3,
                },
                &h.shell.meters,
                h.host.setup(),
            )
        };
        let whole = h
            .ctx
            .tessellate(output.shapes.clone(), output.pixels_per_point);
        let mut painted = h.shell.painted.clone();
        painted[3].hot = !painted[3].hot;
        let kept = pass_with(&painted, output.shapes.clone());
        assert_eq!(
            kept.why_not(),
            Some("a fader painted again is not what the pass painted")
        );
        // A marker lost: the shapes are drawn whole, as egui would.
        let mut shapes = output.shapes.clone();
        let lost = shapes
            .iter()
            .position(|s| read_marker(s).is_some())
            .unwrap();
        shapes.remove(lost);
        let kept = pass_with(&h.shell.painted, shapes);
        assert_eq!(
            kept.why_not(),
            Some("the faders' markers are not where they were painted")
        );
        assert_same(kept.primitives(), &whole, 0);
        // One fader more than was painted.
        let kept = pass_with(&h.shell.painted[1..], output.shapes);
        assert!(kept.why_not().is_some());
    }
}
