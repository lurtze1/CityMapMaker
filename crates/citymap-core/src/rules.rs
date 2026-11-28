//! How a rule of the specification is judged on one candidate place (ARCHITECTURE.md §6,
//! ADR-059, ADR-081). In pass 1 every rule is met or unmet; a graded score is decision #49.

use citymap_specification::direction;
use citymap_specification::specification::{
    Bearing, COMPASS_REGION_WIDTH_DEGREES, CORE_WORD, Rule,
};

use crate::geometry::{self, Point, Polyline};

/// The share of the land's height range, from the top, that counts as high ground, and from
/// the bottom, as low ground: the highest and lowest quarter (ADR-059).
pub const HIGH_OR_LOW_GROUND_SHARE: f64 = 0.25;

/// What judging a rule on one place gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Judgement {
    /// The place meets the rule.
    Met,
    /// The place does not meet the rule.
    Unmet,
    /// The rule cannot be judged yet; the reason says why, as a sentence.
    Skipped(String),
}

/// Something a `near` or `far_from` rule can point at: points, or a line such as a road.
#[derive(Debug)]
pub enum Target<'a> {
    /// Places the target occupies, such as the sites of a district's wards.
    Points(Vec<Point>),
    /// A road's or river's course.
    Line(&'a Polyline),
}

/// What a rule needs to know about the city around a candidate place.
#[expect(
    missing_debug_implementations,
    reason = "it holds a closure, which has no Debug"
)]
pub struct Surroundings<'a> {
    /// The town core, from which compass regions are measured.
    pub core: Point,
    /// The radius around the core that counts as `centre`.
    pub centre_radius_metres: f64,
    /// The lowest and highest heights of the land, in metres.
    pub heights: (f64, f64),
    /// Finds a rule's target by its specification identifier; `None` when the target has no
    /// position yet, such as an unpinned landmark before S2.
    pub target: &'a dyn Fn(&str) -> Option<Target<'a>>,
}

/// What is known about the candidate place itself.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// Where the place lies.
    pub position: Point,
    /// The ground's height there, in metres.
    pub height_metres: f64,
    /// Whether the place touches the sea or a river.
    pub touches_water: bool,
}

/// Judges `rule` on `place`.
pub fn judge(rule: &Rule, place: &Place, surroundings: &Surroundings) -> Judgement {
    let verdict = |met: bool| {
        if met {
            Judgement::Met
        } else {
            Judgement::Unmet
        }
    };
    match rule {
        Rule::CompassRegion {
            region,
            width_degrees,
        } => verdict(in_region(
            *region,
            *width_degrees,
            place.position,
            surroundings,
        )),
        Rule::NotInCompassRegion {
            region,
            width_degrees,
        } => verdict(!in_region(
            *region,
            *width_degrees,
            place.position,
            surroundings,
        )),
        Rule::Near {
            target,
            within_metres,
        } => distance(target, place.position, surroundings)
            .map_or_else(skipped(target), |metres| {
                verdict(metres <= within_metres.get())
            }),
        Rule::FarFrom {
            target,
            beyond_metres,
        } => distance(target, place.position, surroundings)
            .map_or_else(skipped(target), |metres| {
                verdict(metres > beyond_metres.get())
            }),
        Rule::OnWater => verdict(place.touches_water),
        Rule::AwayFromWater => verdict(!place.touches_water),
        Rule::OnHighGround => {
            let (lowest, highest) = surroundings.heights;
            verdict(place.height_metres >= highest - HIGH_OR_LOW_GROUND_SHARE * (highest - lowest))
        }
        Rule::OnLowGround => {
            let (lowest, highest) = surroundings.heights;
            verdict(place.height_metres <= lowest + HIGH_OR_LOW_GROUND_SHARE * (highest - lowest))
        }
        Rule::InsideWalls { .. }
        | Rule::OutsideWalls { .. }
        | Rule::InDistrict { .. }
        | Rule::NotInDistrict { .. }
        | Rule::MinSpacing { .. } => Judgement::Skipped(
            "this rule is judged for landmarks, open spaces and crossings, from milestone 4"
                .to_string(),
        ),
    }
}

fn skipped(target: &str) -> impl FnOnce() -> Judgement + '_ {
    move || {
        Judgement::Skipped(format!(
            "`{target}` has no position yet: an unpinned landmark, open space or crossing is \
             placed in milestone 4 (#50), and a district in a ring farther out is placed later"
        ))
    }
}

fn distance(target: &str, from: Point, surroundings: &Surroundings) -> Option<f64> {
    if target == CORE_WORD {
        return Some(metres_between(from, surroundings.core));
    }
    match (surroundings.target)(target)? {
        Target::Points(points) => points
            .iter()
            .map(|point| metres_between(from, *point))
            .reduce(f64::min),
        Target::Line(line) => Some(metres_between(from, geometry::closest_point(line, from))),
    }
}

fn metres_between(first: Point, second: Point) -> f64 {
    let (east, north) = (
        second.x.get() - first.x.get(),
        second.y.get() - first.y.get(),
    );
    (east * east + north * north).sqrt()
}

/// Whether `position` lies in the slice of `width_degrees` around `region` seen from the core,
/// or within the centre radius for `centre`. The slice test compares the angle by its cosine,
/// cos(width / 2) = ±√((1 + cos width) / 2), so it needs no inverse trigonometry.
fn in_region(
    region: Bearing,
    width_degrees: Option<u16>,
    position: Point,
    surroundings: &Surroundings,
) -> bool {
    let degrees = match region {
        Bearing::Degrees(degrees) => degrees,
        Bearing::Word(word) => match word.bearing() {
            Some(degrees) => degrees,
            None => return centre(position, surroundings),
        },
    };
    let width = width_degrees.unwrap_or(COMPASS_REGION_WIDTH_DEGREES);
    if width >= 360 {
        return true;
    }
    let (east, north) = (
        position.x.get() - surroundings.core.x.get(),
        position.y.get() - surroundings.core.y.get(),
    );
    let length = (east * east + north * north).sqrt();
    if length == 0.0 {
        return true;
    }
    let toward = direction::toward(degrees);
    let cosine = (east * toward.x + north * toward.y) / length;
    let half = f64::midpoint(1.0, direction::toward(width).y)
        .max(0.0)
        .sqrt();
    let half = if width > 180 { -half } else { half };
    cosine >= half
}

fn centre(position: Point, surroundings: &Surroundings) -> bool {
    metres_between(position, surroundings.core) <= surroundings.centre_radius_metres
}

#[cfg(test)]
mod tests {
    use super::*;
    use citymap_specification::specification::CompassRegion;
    use citymap_specification::units::{Length, SignedLength};

    fn point(x: f64, y: f64) -> Point {
        Point {
            x: SignedLength::new(x).expect("a valid length"),
            y: SignedLength::new(y).expect("a valid length"),
        }
    }

    fn place(x: f64, y: f64, height_metres: f64, touches_water: bool) -> Place {
        Place {
            position: point(x, y),
            height_metres,
            touches_water,
        }
    }

    fn judged(rule: &Rule, place: &Place) -> Judgement {
        let line = Polyline::new(vec![point(0.0, 900.0), point(1000.0, 900.0)])
            .expect("two points make a line");
        let target = |name: &str| match name {
            "harbour" => Some(Target::Points(vec![point(500.0, 100.0)])),
            "high_road" => Some(Target::Line(&line)),
            _ => None,
        };
        let surroundings = Surroundings {
            core: point(500.0, 500.0),
            centre_radius_metres: 150.0,
            heights: (0.0, 40.0),
            target: &target,
        };
        judge(rule, place, &surroundings)
    }

    fn compass(region: Bearing, width_degrees: Option<u16>) -> Rule {
        Rule::CompassRegion {
            region,
            width_degrees,
        }
    }

    #[test]
    fn a_compass_slice_holds_what_lies_within_half_its_width_of_the_bearing() {
        let north_east = compass(Bearing::Word(CompassRegion::NorthEast), None);
        assert_eq!(
            judged(&north_east, &place(700.0, 700.0, 0.0, false)),
            Judgement::Met
        );
        assert_eq!(
            judged(&north_east, &place(500.0, 800.0, 0.0, false)),
            Judgement::Unmet
        );
        let wide = compass(Bearing::Degrees(0), Some(91));
        assert_eq!(
            judged(&wide, &place(800.0, 800.0, 0.0, false)),
            Judgement::Met
        );
        let narrow = compass(Bearing::Degrees(0), Some(89));
        assert_eq!(
            judged(&narrow, &place(800.0, 800.0, 0.0, false)),
            Judgement::Unmet
        );
        let most = compass(Bearing::Degrees(0), Some(300));
        assert_eq!(
            judged(&most, &place(800.0, 400.0, 0.0, false)),
            Judgement::Met
        );
        assert_eq!(
            judged(&most, &place(500.0, 100.0, 0.0, false)),
            Judgement::Unmet
        );
    }

    #[test]
    fn the_centre_is_the_circle_around_the_core() {
        let centre = compass(Bearing::Word(CompassRegion::Centre), None);
        assert_eq!(
            judged(&centre, &place(600.0, 600.0, 0.0, false)),
            Judgement::Met
        );
        assert_eq!(
            judged(&centre, &place(700.0, 500.0, 0.0, false)),
            Judgement::Unmet
        );
    }

    #[test]
    fn near_and_far_measure_to_points_lines_and_the_core() {
        let length = |metres: f64| Length::new(metres).expect("a valid length");
        let near = |target: &str, metres: f64| Rule::Near {
            target: target.to_string(),
            within_metres: length(metres),
        };
        assert_eq!(
            judged(&near("harbour", 150.0), &place(500.0, 200.0, 0.0, false)),
            Judgement::Met
        );
        assert_eq!(
            judged(&near("harbour", 50.0), &place(500.0, 200.0, 0.0, false)),
            Judgement::Unmet
        );
        assert_eq!(
            judged(&near("high_road", 10.0), &place(30.0, 895.0, 0.0, false)),
            Judgement::Met
        );
        assert_eq!(
            judged(&near(CORE_WORD, 10.0), &place(505.0, 500.0, 0.0, false)),
            Judgement::Met
        );
        let far = Rule::FarFrom {
            target: "harbour".to_string(),
            beyond_metres: length(300.0),
        };
        assert_eq!(
            judged(&far, &place(500.0, 500.0, 0.0, false)),
            Judgement::Met
        );
        assert!(matches!(
            judged(&near("old_mill", 100.0), &place(0.0, 0.0, 0.0, false)),
            Judgement::Skipped(_)
        ));
    }

    #[test]
    fn water_and_height_rules_read_the_place() {
        assert_eq!(
            judged(&Rule::OnWater, &place(0.0, 0.0, 0.0, true)),
            Judgement::Met
        );
        assert_eq!(
            judged(&Rule::AwayFromWater, &place(0.0, 0.0, 0.0, true)),
            Judgement::Unmet
        );
        assert_eq!(
            judged(&Rule::OnHighGround, &place(0.0, 0.0, 30.0, false)),
            Judgement::Met
        );
        assert_eq!(
            judged(&Rule::OnHighGround, &place(0.0, 0.0, 29.0, false)),
            Judgement::Unmet
        );
        assert_eq!(
            judged(&Rule::OnLowGround, &place(0.0, 0.0, 10.0, false)),
            Judgement::Met
        );
        assert_eq!(
            judged(&Rule::OnLowGround, &place(0.0, 0.0, 11.0, false)),
            Judgement::Unmet
        );
    }
}
