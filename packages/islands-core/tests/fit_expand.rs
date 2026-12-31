use ghostex_islands_core::layout::lane_layout;
use ghostex_islands_core::*;

const LAPTOP: (f32, f32) = (1440.0, 900.0);

/// A lane with one column per entry, holding that many islands.
fn lane(stacks: &[usize]) -> Lane {
    let mut lane = Lane::new(LaneId(1));
    let mut id = 0;
    lane.columns = stacks
        .iter()
        .map(|&n| {
            let tiles = (0..n)
                .map(|_| {
                    id += 1;
                    let content = Content {
                        id: ContentId(id),
                        kind: if id % 2 == 0 {
                            ContentKind::Page
                        } else {
                            ContentKind::Terminal
                        },
                    };
                    Tile::new(&[content], 0, 1.0)
                })
                .collect();
            Column::new(tiles, Width::Auto)
        })
        .collect();
    lane
}

fn scene(stacks: &[usize]) -> Scene {
    let mut scene = Scene::new(Lanes::new(vec![lane(stacks)], None, 0));
    let (w, h) = LAPTOP;
    scene.set_area(Size { w, h }, Rect::new(0.0, 0.0, w, h));
    scene.set_fit_all(true);
    scene
}

fn view() -> Size {
    Size {
        w: LAPTOP.0,
        h: LAPTOP.1,
    }
}

/// The widths as drawn with everything fitted.
fn widths(scene: &Scene) -> Vec<f32> {
    let layout = lane_layout(scene.lanes.current().unwrap(), view(), None, None, true);
    assert!(layout.fits);
    assert_eq!(layout.max_cam, 0.0);
    assert!((layout.total - LAPTOP.0).abs() < 1.0, "{}", layout.total);
    layout.columns.iter().map(|c| c.2).collect()
}

fn heights(scene: &Scene, col: usize) -> Vec<f32> {
    let lane = scene.lanes.current().unwrap();
    let layout = lane_layout(lane, view(), None, None, true);
    lane.columns[col]
        .tiles
        .iter()
        .map(|t| layout.tiles.iter().find(|r| r.0 == t.id).unwrap().1.h)
        .collect()
}

fn focus(scene: &mut Scene, col: usize, tile: usize) {
    let id = scene.lanes.current().unwrap().columns[col].tiles[tile].id;
    scene.act(Action::FocusTile(id));
}

fn even(values: &[f32]) -> bool {
    values.iter().all(|v| (v - values[0]).abs() < 0.5)
}

#[test]
fn without_the_setting_many_columns_still_scroll() {
    let layout = lane_layout(&lane(&[1; 5]), view(), None, None, false);
    assert!(!layout.fits);
    assert!(layout.total > LAPTOP.0);
}

#[test]
fn every_column_fits_and_they_are_even() {
    for n in 2..=8 {
        let w = widths(&scene(&vec![1; n]));
        assert_eq!(w.len(), n);
        assert!(even(&w), "{n}: {w:?}");
    }
}

#[test]
fn expanding_then_again_goes_even() {
    let mut s = scene(&[1; 4]);
    focus(&mut s, 2, 0);
    assert!(s.act(Action::ToggleExpand));
    let w = widths(&s);
    assert!(w[2] > 0.6 * LAPTOP.0, "{w:?}");
    assert!(even(&[w[0], w[1], w[3]]) && w[0] > 100.0, "{w:?}");
    assert!(s.act(Action::ToggleExpand));
    assert!(even(&widths(&s)));
}

#[test]
fn expanding_another_moves_the_room_to_it() {
    let mut s = scene(&[1; 3]);
    focus(&mut s, 0, 0);
    s.act(Action::ToggleExpand);
    focus(&mut s, 1, 0);
    s.act(Action::ToggleExpand);
    let w = widths(&s);
    assert!(w[1] > w[0] * 3.0 && (w[0] - w[2]).abs() < 0.5, "{w:?}");
}

#[test]
fn a_stacked_island_grows_in_both_directions() {
    let mut s = scene(&[3, 1]);
    focus(&mut s, 0, 1);
    s.act(Action::ToggleExpand);
    let h = heights(&s, 0);
    assert!(h[1] > h[0] * 2.9 && (h[0] - h[2]).abs() < 0.5, "{h:?}");
    assert!(widths(&s)[0] > widths(&s)[1]);
    // Another in the same column: it is not expanded yet, so this moves the room, not evens.
    focus(&mut s, 0, 2);
    s.act(Action::ToggleExpand);
    let h = heights(&s, 0);
    assert!(h[2] > h[0] * 2.9, "{h:?}");
    s.act(Action::ToggleExpand);
    assert!(even(&heights(&s, 0)) && even(&widths(&s)));
}

#[test]
fn one_column_resizes_its_stack_only() {
    let mut s = scene(&[2]);
    focus(&mut s, 0, 0);
    assert!(s.act(Action::ToggleExpand));
    let h = heights(&s, 0);
    assert!(h[0] > h[1], "{h:?}");
    s.act(Action::ToggleExpand);
    assert!(even(&heights(&s, 0)));
}

#[test]
fn a_lone_island_has_nothing_to_resize() {
    assert!(!scene(&[1]).act(Action::ToggleExpand));
}

#[test]
fn filling_the_view_still_works() {
    let mut s = scene(&[1; 4]);
    focus(&mut s, 1, 0);
    s.act(Action::ToggleFill);
    let lane = s.lanes.current().unwrap();
    assert!(!lane_layout(lane, view(), None, None, true).fits);
    // A double click from there expands, and the others come back into view.
    s.act(Action::ToggleExpand);
    assert!(widths(&s)[1] > 0.6 * LAPTOP.0);
}

#[test]
fn expanding_leaves_the_others_wide_enough_to_use() {
    for n in 2..=8 {
        let mut s = scene(&vec![1; n]);
        focus(&mut s, 0, 0);
        s.act(Action::ToggleExpand);
        let w = widths(&s);
        let least = 180.0_f32.min(w.iter().sum::<f32>() / n as f32);
        assert!(w.iter().all(|w| *w >= least - 0.5), "{n}: {w:?}");
        assert!(w[0] >= w[1] - 0.5, "{n}: {w:?}");
    }
}

#[test]
fn a_tall_stack_keeps_every_island_usable() {
    let mut s = scene(&[4]);
    focus(&mut s, 0, 0);
    s.act(Action::ToggleExpand);
    let h = heights(&s, 0);
    assert!(h.iter().all(|h| *h >= 175.5) && h[0] > h[1], "{h:?}");
}
