//! The rules of [`Metric`].
//!
//! Pattern: Strategy – each rule is one pair of points and what their distance must be.

use async_trait::async_trait;
use fs_kernel_types::{Decimal, GeoPoint, Measure, UnitRef};
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Suite, SuiteId, Verdict};

use super::GeoKitCode;
use crate::Metric;

/// What the suite runs on: the metric under test.
pub type MetricFixture = Box<dyn Metric>;

/// A degree pair as latitude, longitude.
type At = (f64, f64);

/// The suite every `Metric` runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct MetricSuite;

/// Whether the distances a promise looks at are as they must be; `None` when one could not be measured.
type Holds = fn(&dyn Metric) -> Option<bool>;

/// One promise: the distances of these pairs must hold together.
struct Promise {
    id: RuleId,
    holds: Holds,
}

fn measure(metric: &dyn Metric, from: At, to: At) -> Option<Measure> {
    let point = |(lat, lon): At| GeoPoint::from_lat_lon(lat, lon).ok();
    metric.distance(&point(from)?, &point(to)?).ok()
}

const HAMBURG: At = (53.55, 9.99);
const SYDNEY: At = (-33.87, 151.21);

fn zero_for_the_same_point(m: &dyn Metric) -> Option<bool> {
    Some(measure(m, HAMBURG, HAMBURG)?.value.is_zero())
}

fn symmetric(m: &dyn Metric) -> Option<bool> {
    Some(measure(m, HAMBURG, SYDNEY)? == measure(m, SYDNEY, HAMBURG)?)
}

fn never_negative(m: &dyn Metric) -> Option<bool> {
    let there = measure(m, HAMBURG, SYDNEY)?;
    let back = measure(m, SYDNEY, HAMBURG)?;
    Some(!there.value.is_negative() && !back.value.is_negative())
}

fn in_metres(m: &dyn Metric) -> Option<bool> {
    Some(measure(m, HAMBURG, SYDNEY)?.unit == UnitRef::ece("MTR").ok()?)
}

fn short_way_over_the_antimeridian(m: &dyn Metric) -> Option<bool> {
    let across = measure(m, (0.0, 179.5), (0.0, -179.5))?;
    Some(across.value < Decimal::from_i64(200_000))
}

fn a_pole_is_one_point(m: &dyn Metric) -> Option<bool> {
    let north = measure(m, (90.0, 10.0), (90.0, -120.0))?;
    let south = measure(m, (-90.0, 0.0), (-90.0, 179.0))?;
    Some(north.value.is_zero() && south.value.is_zero())
}

#[async_trait(?Send)]
impl Rule<MetricFixture> for Promise {
    fn id(&self) -> RuleId {
        self.id
    }

    async fn check(&self, fixture: &mut MetricFixture, _cx: &Cx) -> Verdict {
        GeoKitCode::Distance.unless((self.holds)(fixture.as_ref()) == Some(true))
    }
}

impl Suite<MetricFixture> for MetricSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("geo.metric")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<MetricFixture>>> {
        let promises: [(&'static str, Holds); 6] = [
            ("metric.same-point-is-zero", zero_for_the_same_point),
            ("metric.symmetric", symmetric),
            ("metric.never-negative", never_negative),
            ("metric.metres", in_metres),
            ("metric.short-way", short_way_over_the_antimeridian),
            ("metric.pole-is-one-point", a_pole_is_one_point),
        ];
        promises
            .into_iter()
            .map(|(id, holds)| {
                let id = RuleId::new(id);
                Box::new(Promise { id, holds }) as Box<dyn Rule<MetricFixture>>
            })
            .collect()
    }
}
