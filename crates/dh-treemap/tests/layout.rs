use dh_treemap::*;

fn items(weights: &[u64]) -> Vec<WeightedItem> {
    weights
        .iter()
        .enumerate()
        .map(|(i, &weight)| WeightedItem {
            id: format!("node-{i:04}"),
            weight,
            duplicate_ratio: (i % 3) as f64 / 2.0,
        })
        .collect()
}
fn options(width: f64, height: f64) -> LayoutOptions {
    LayoutOptions {
        width,
        height,
        min_area: 0.0,
    }
}

fn assert_geometry(input: &[WeightedItem], layout: &Layout) {
    let expected: u64 = input.iter().map(|i| i.weight).sum();
    assert_eq!(layout.total_weight, expected);
    assert_eq!(
        layout.rectangles.iter().map(|r| r.weight).sum::<u64>(),
        expected
    );
    let area: f64 = layout.rectangles.iter().map(|r| r.width * r.height).sum();
    assert!(
        (area - if expected > 0 { 1.0 } else { 0.0 }).abs() < 1e-10,
        "area {area}"
    );
    let mut ids = Vec::new();
    for (i, rect) in layout.rectangles.iter().enumerate() {
        for value in [
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            rect.duplicate_ratio,
        ] {
            assert!(
                value.is_finite() && (0.0..=1.0).contains(&value),
                "{rect:?}"
            );
        }
        assert!(rect.width > 0.0 && rect.height > 0.0, "{rect:?}");
        assert!(rect.x + rect.width <= 1.0 + 1e-12 && rect.y + rect.height <= 1.0 + 1e-12);
        assert!(
            (rect.width * rect.height - rect.weight as f64 / expected as f64).abs() < 1e-10,
            "{rect:?}"
        );
        match &rect.target {
            LayoutTarget::Node { id } => ids.push(id.clone()),
            LayoutTarget::Other { member_ids } => ids.extend(member_ids.clone()),
        }
        for other in &layout.rectangles[i + 1..] {
            let overlap_x =
                ((rect.x + rect.width).min(other.x + other.width) - rect.x.max(other.x)).max(0.0);
            let overlap_y =
                ((rect.y + rect.height).min(other.y + other.height) - rect.y.max(other.y)).max(0.0);
            assert!(overlap_x * overlap_y < 1e-12, "overlap {rect:?}, {other:?}");
        }
    }
    ids.sort();
    let mut expected_ids: Vec<_> = input
        .iter()
        .filter(|i| i.weight > 0)
        .map(|i| i.id.clone())
        .collect();
    expected_ids.sort();
    assert_eq!(ids, expected_ids);
    let mut zero_ids: Vec<_> = input
        .iter()
        .filter(|i| i.weight == 0)
        .map(|i| i.id.clone())
        .collect();
    zero_ids.sort();
    assert_eq!(zero_ids, layout.zero_weight_ids);
}

#[test]
fn known_squarified_layout_preserves_area_and_does_not_overlap() {
    let input = items(&[6, 6, 4, 3, 2, 2, 1]);
    let result = layout(&input, options(100.0, 60.0)).unwrap();
    assert_geometry(&input, &result);
    assert_eq!(result.rectangles.len(), 7);
}

#[test]
fn empty_and_zero_weight_layouts_have_no_invented_area() {
    for input in [vec![], items(&[0, 0, 0])] {
        let result = layout(&input, LayoutOptions::default()).unwrap();
        assert_geometry(&input, &result);
        assert!(result.rectangles.is_empty());
    }
}

#[test]
fn a_single_positive_item_fills_the_canvas() {
    let input = items(&[0, 5, 0]);
    let result = layout(&input, options(100.0, 800.0)).unwrap();
    assert_geometry(&input, &result);
    let rect = &result.rectangles[0];
    assert_eq!(
        (rect.x, rect.y, rect.width, rect.height),
        (0.0, 0.0, 1.0, 1.0)
    );
}

#[test]
fn actual_viewport_aspect_changes_placement_not_weights() {
    let input = items(&[10, 9, 8, 7, 6]);
    let wide = layout(&input, options(1200.0, 300.0)).unwrap();
    let tall = layout(&input, options(300.0, 1200.0)).unwrap();
    assert_geometry(&input, &wide);
    assert_geometry(&input, &tall);
    assert_ne!(wide.rectangles, tall.rectangles);
    assert_eq!(wide, layout(&input, options(12.0, 3.0)).unwrap());
}

#[test]
fn permutation_does_not_change_layout_or_other_members() {
    let input = items(&[100, 10, 10, 1, 1, 1, 0]);
    let mut reverse = input.clone();
    reverse.reverse();
    let options = LayoutOptions {
        min_area: 0.02,
        ..LayoutOptions::default()
    };
    assert_eq!(
        layout(&input, options).unwrap(),
        layout(&reverse, options).unwrap()
    );
}

#[test]
fn tiny_items_are_navigable_other_with_weighted_colour() {
    let input = vec![
        WeightedItem {
            id: "large".into(),
            weight: 90,
            duplicate_ratio: 0.0,
        },
        WeightedItem {
            id: "small-a".into(),
            weight: 1,
            duplicate_ratio: 1.0,
        },
        WeightedItem {
            id: "small-b".into(),
            weight: 2,
            duplicate_ratio: 0.0,
        },
        WeightedItem {
            id: "empty".into(),
            weight: 0,
            duplicate_ratio: 0.0,
        },
    ];
    let result = layout(
        &input,
        LayoutOptions {
            min_area: 0.05,
            ..LayoutOptions::default()
        },
    )
    .unwrap();
    assert_geometry(&input, &result);
    let other = result
        .rectangles
        .iter()
        .find(|r| matches!(r.target, LayoutTarget::Other { .. }))
        .unwrap();
    assert_eq!(other.weight, 3);
    assert!((other.duplicate_ratio - 1.0 / 3.0).abs() < 1e-12);
    assert_eq!(
        other.target,
        LayoutTarget::Other {
            member_ids: vec!["small-a".into(), "small-b".into()]
        }
    );
}

#[test]
fn all_small_items_can_form_one_other_rectangle() {
    let input = items(&[1, 1, 1, 1]);
    let result = layout(
        &input,
        LayoutOptions {
            min_area: 0.8,
            ..LayoutOptions::default()
        },
    )
    .unwrap();
    assert_geometry(&input, &result);
    assert_eq!(result.rectangles.len(), 1);
    assert!(matches!(
        result.rectangles[0].target,
        LayoutTarget::Other { .. }
    ));
}

#[test]
fn invalid_viewports_and_thresholds_are_rejected_even_for_empty_inputs() {
    for (width, height) in [
        (0.0, 1.0),
        (1.0, -1.0),
        (f64::NAN, 1.0),
        (1.0, f64::INFINITY),
        (1e-300, 1e300),
        (f64::MAX, 1e-300),
    ] {
        assert_eq!(
            layout(&[], options(width, height)),
            Err(LayoutError::InvalidViewport)
        );
    }
    for threshold in [-0.1, 1.1, f64::NAN, f64::INFINITY] {
        assert_eq!(
            layout(
                &[],
                LayoutOptions {
                    min_area: threshold,
                    ..LayoutOptions::default()
                }
            ),
            Err(LayoutError::InvalidThreshold)
        );
    }
}

#[test]
fn duplicate_ids_invalid_ratios_and_overflow_are_not_silently_accepted() {
    let mut input = items(&[1, 2]);
    input[1].id = input[0].id.clone();
    assert_eq!(
        layout(&input, LayoutOptions::default()),
        Err(LayoutError::InvalidId)
    );
    input[1].id.clear();
    assert_eq!(
        layout(&input, LayoutOptions::default()),
        Err(LayoutError::InvalidId)
    );
    for ratio in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
        let mut input = items(&[1]);
        input[0].duplicate_ratio = ratio;
        assert_eq!(
            layout(&input, LayoutOptions::default()),
            Err(LayoutError::InvalidRatio)
        );
    }
    assert_eq!(
        layout(&items(&[u64::MAX, 1]), LayoutOptions::default()),
        Err(LayoutError::WeightOverflow)
    );
}

#[test]
fn extreme_representable_weights_keep_finite_nonoverlapping_rectangles() {
    let mut weights = vec![u64::MAX - 32];
    weights.extend([1; 32]);
    let input = items(&weights);
    for (width, height) in [(1.0, 1.0), (1e6, 1.0), (1.0, 1e6)] {
        assert_geometry(&input, &layout(&input, options(width, height)).unwrap());
    }
}

#[test]
fn deterministic_generated_cases_preserve_geometry_across_shapes_and_thresholds() {
    let mut seed = 92813_u64;
    for case in 0..80 {
        let weights: Vec<_> = (0..1 + case % 71)
            .map(|_| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                (seed >> 32) % 10001
            })
            .collect();
        let input = items(&weights);
        for (width, height) in [(80.0, 24.0), (1200.0, 800.0), (400.0, 1000.0)] {
            for threshold in [0.0, 0.01, 0.1] {
                let result = layout(
                    &input,
                    LayoutOptions {
                        width,
                        height,
                        min_area: threshold,
                    },
                )
                .unwrap();
                assert_geometry(&input, &result);
            }
        }
    }
}

#[test]
fn layout_roundtrips_as_shared_json_without_nonfinite_values() {
    let result = layout(&items(&[9, 2, 1]), LayoutOptions::default()).unwrap();
    let json = serde_json::to_string(&result).unwrap();
    assert_eq!(serde_json::from_str::<Layout>(&json).unwrap(), result);
}
