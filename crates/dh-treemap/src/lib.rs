use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeightedItem {
    pub id: String,
    pub weight: u64,
    pub duplicate_ratio: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayoutOptions {
    pub width: f64,
    pub height: f64,
    /// Normalised area threshold. Zero keeps every positive-weight item.
    pub min_area: f64,
}

impl Default for LayoutOptions {
    fn default() -> Self {
        Self {
            width: 1200.0,
            height: 800.0,
            min_area: 0.0001,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LayoutTarget {
    Node { id: String },
    Other { member_ids: Vec<String> },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rectangle {
    pub target: LayoutTarget,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub weight: u64,
    pub duplicate_ratio: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub rectangles: Vec<Rectangle>,
    /// Retained for list navigation; no area is invented for zero weights.
    pub zero_weight_ids: Vec<String>,
    pub total_weight: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutError {
    InvalidViewport,
    InvalidThreshold,
    InvalidRatio,
    InvalidId,
    WeightOverflow,
}
impl std::fmt::Display for LayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for LayoutError {}

struct Tile {
    target: LayoutTarget,
    weight: u64,
    ratio: f64,
    key: String,
}
struct Bounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// Squarified layout following Bruls, Huizing and van Wijk (2000).
/// Coordinates are normalised; aspect optimisation uses the actual viewport.
pub fn layout(items: &[WeightedItem], options: LayoutOptions) -> Result<Layout, LayoutError> {
    let aspect = options.width / options.height;
    if !options.width.is_finite()
        || !options.height.is_finite()
        || options.width <= 0.0
        || options.height <= 0.0
        || !aspect.is_finite()
        || !(1e-6..=1e6).contains(&aspect)
    {
        return Err(LayoutError::InvalidViewport);
    }
    if !options.min_area.is_finite() || !(0.0..=1.0).contains(&options.min_area) {
        return Err(LayoutError::InvalidThreshold);
    }
    let mut ids = BTreeSet::new();
    let mut total = 0_u64;
    for item in items {
        if item.id.is_empty() || !ids.insert(item.id.clone()) {
            return Err(LayoutError::InvalidId);
        }
        if !item.duplicate_ratio.is_finite() || !(0.0..=1.0).contains(&item.duplicate_ratio) {
            return Err(LayoutError::InvalidRatio);
        }
        total = total
            .checked_add(item.weight)
            .ok_or(LayoutError::WeightOverflow)?;
    }
    let mut result = Layout {
        rectangles: Vec::new(),
        zero_weight_ids: items
            .iter()
            .filter(|i| i.weight == 0)
            .map(|i| i.id.clone())
            .collect(),
        total_weight: total,
    };
    result.zero_weight_ids.sort();
    if total == 0 {
        return Ok(result);
    }
    let mut tiles = Vec::new();
    let mut other_ids = Vec::new();
    let mut other_weight = 0_u64;
    let mut other_colour = 0.0;
    // Sort before floating-point reductions to make the result input-order independent.
    let mut ordered: Vec<_> = items.iter().collect();
    ordered.sort_by(|a, b| a.id.cmp(&b.id));
    for item in ordered.into_iter().filter(|i| i.weight > 0) {
        if (item.weight as f64 / total as f64) < options.min_area {
            other_ids.push(item.id.clone());
            other_weight += item.weight;
            other_colour += item.weight as f64 * item.duplicate_ratio;
        } else {
            tiles.push(Tile {
                target: LayoutTarget::Node {
                    id: item.id.clone(),
                },
                weight: item.weight,
                ratio: item.duplicate_ratio,
                key: format!("0:{}", item.id),
            });
        }
    }
    if !other_ids.is_empty() {
        tiles.push(Tile {
            target: LayoutTarget::Other {
                member_ids: other_ids,
            },
            weight: other_weight,
            ratio: (other_colour / other_weight as f64).clamp(0.0, 1.0),
            key: "1:other".into(),
        });
    }
    tiles.sort_by(|a, b| b.weight.cmp(&a.weight).then(a.key.cmp(&b.key)));
    let areas: Vec<f64> = tiles
        .iter()
        .map(|t| t.weight as f64 / total as f64 * aspect)
        .collect();
    let mut bounds = Bounds {
        x: 0.0,
        y: 0.0,
        width: aspect,
        height: 1.0,
    };
    let mut start = 0;
    while start < tiles.len() {
        let side = bounds.width.min(bounds.height);
        let mut end = start + 1;
        let mut sum = areas[start];
        let mut min = sum;
        let mut max = sum;
        let mut worst = aspect_cost(sum, min, max, side);
        while end < tiles.len() {
            let area = areas[end];
            let next = aspect_cost(sum + area, min.min(area), max.max(area), side);
            if next > worst {
                break;
            }
            sum += area;
            min = min.min(area);
            max = max.max(area);
            worst = next;
            end += 1;
        }
        place_row(
            &tiles[start..end],
            &areas[start..end],
            sum,
            &mut bounds,
            aspect,
            end == tiles.len(),
            &mut result.rectangles,
        );
        start = end;
    }
    Ok(result)
}

fn aspect_cost(sum: f64, min: f64, max: f64, side: f64) -> f64 {
    let square = side * side;
    let sum_square = sum * sum;
    (square * max / sum_square).max(sum_square / (square * min))
}

fn place_row(
    tiles: &[Tile],
    areas: &[f64],
    sum: f64,
    bounds: &mut Bounds,
    aspect: f64,
    final_row: bool,
    output: &mut Vec<Rectangle>,
) {
    let vertical = bounds.width >= bounds.height;
    let (length, breadth) = if vertical {
        (bounds.height, bounds.width)
    } else {
        (bounds.width, bounds.height)
    };
    // Reserve a representable remainder even when a huge weight rounds to the
    // entire area. The resulting subpixel error is below floating-point tolerance.
    let strip = if final_row {
        breadth
    } else {
        (sum / length).min(breadth * (1.0 - 8.0 * f64::EPSILON))
    };
    let mut offset = 0.0;
    for (index, tile) in tiles.iter().enumerate() {
        let extent = if index + 1 == tiles.len() {
            length - offset
        } else {
            (areas[index] / sum * length).min(length - offset)
        };
        let (x, y, width, height) = if vertical {
            (bounds.x, bounds.y + offset, strip, extent)
        } else {
            (bounds.x + offset, bounds.y, extent, strip)
        };
        let x = (x / aspect).clamp(0.0, 1.0);
        let y = y.clamp(0.0, 1.0);
        output.push(Rectangle {
            target: tile.target.clone(),
            x,
            y,
            width: (width / aspect).max(0.0).min(1.0 - x),
            height: height.max(0.0).min(1.0 - y),
            weight: tile.weight,
            duplicate_ratio: tile.ratio,
        });
        offset += extent;
    }
    if vertical {
        bounds.x += strip;
        bounds.width -= strip;
    } else {
        bounds.y += strip;
        bounds.height -= strip;
    }
}
