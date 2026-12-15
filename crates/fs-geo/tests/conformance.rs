//! Every implementor of `Metric` and `Specification` runs the kit of its trait; mutants prove the rules can fail.

use fs_geo::kit::{MetricFixture, MetricSuite, SpecificationFixture, SpecificationSuite, ToWire};
use fs_geo::{
    GeoCode, Metric, Rfc5870, Rfc7946, Rfc7946Feature, Specification, StoredGeometry, Wgs84Geodesic,
};
use fs_kernel_types::coded::Coded;
use fs_kernel_types::{Decimal, GeoPoint, Measure, UnitRef};
use fs_kernel_types_conformance::{Applied, Mutant, MutantId, Options, RuleId, prove, run};

const POINT: &str = r#"{"type":"Point","coordinates":[9.99,53.55]}"#;
const POLYGON: &str = r#"{"type":"Polygon","coordinates":[[[0,0],[2,0],[2,1],[0,0]]]}"#;
const NOWHERE: &str = r#"{"type":"Feature","geometry":null,"properties":null}"#;
const FEATURE: &str =
    r#"{"type":"Feature","geometry":{"type":"Point","coordinates":[1,2]},"properties":{}}"#;

#[tokio::test]
async fn the_geodesic_is_a_metric() {
    let mut fixture: MetricFixture = Box::new(Wgs84Geodesic);
    let report = run(&MetricSuite, &mut fixture, &Options::default()).await;
    assert!(report.is_conformant(), "{:?}", report.failures);
}

#[tokio::test]
async fn every_specification_conforms() {
    for (name, mut fixture) in [
        (
            "Rfc5870",
            SpecificationFixture::new(
                Rfc5870,
                &["geo:53.55,9.99", "geo:90,180", "geo:1,180,5;u=3"],
            ),
        ),
        (
            "Rfc7946",
            SpecificationFixture::new(Rfc7946, &[POINT, POLYGON]),
        ),
        (
            "StoredGeometry",
            SpecificationFixture::new(StoredGeometry, &[POINT, POLYGON]),
        ),
        (
            "Rfc7946Feature",
            SpecificationFixture::new(Rfc7946Feature, &[NOWHERE, FEATURE]),
        ),
    ] {
        let report = run(&SpecificationSuite, &mut fixture, &Options::default()).await;
        assert!(report.is_conformant(), "{name}: {:?}", report.failures);
    }
}

/// A metric that is wrong in every way a rule looks at: negative, one-sided, in kilometres.
struct Wrong;

impl Metric for Wrong {
    fn distance(&self, from: &GeoPoint, _to: &GeoPoint) -> Result<Measure, Coded<GeoCode>> {
        let value = if from.lat() > 0.0 { -1 } else { -300_000 };
        let unit = UnitRef::ece("KMT").map_err(|_| Coded::new(GeoCode::Measure))?;
        Ok(Measure::new(Decimal::from_i64(value), unit))
    }
}

struct Far;

impl Metric for Far {
    fn distance(&self, _from: &GeoPoint, _to: &GeoPoint) -> Result<Measure, Coded<GeoCode>> {
        let unit = UnitRef::ece("MTR").map_err(|_| Coded::new(GeoCode::Measure))?;
        Ok(Measure::new(Decimal::from_i64(300_000), unit))
    }
}

struct Break<F> {
    id: &'static str,
    fails: &'static [&'static str],
    with: fn() -> F,
}

impl<F> Mutant<F> for Break<F> {
    fn id(&self) -> MutantId {
        MutantId::new(self.id)
    }

    fn must_fail(&self) -> Vec<RuleId> {
        self.fails.iter().map(|&rule| RuleId::new(rule)).collect()
    }

    fn apply(&self, fixture: &mut F) -> Applied {
        *fixture = (self.with)();
        Applied::Yes
    }
}

#[tokio::test]
async fn every_metric_rule_can_fail() {
    let mutants: Vec<Box<dyn Mutant<MetricFixture>>> = vec![
        Box::new(Break {
            id: "wrong",
            fails: &[
                "metric.same-point-is-zero",
                "metric.symmetric",
                "metric.never-negative",
                "metric.metres",
            ],
            with: || -> MetricFixture { Box::new(Wrong) },
        }),
        Box::new(Break {
            id: "far",
            fails: &["metric.short-way", "metric.pole-is-one-point"],
            with: || -> MetricFixture { Box::new(Far) },
        }),
    ];
    let fresh = || -> Box<MetricFixture> { Box::new(Box::new(Wgs84Geodesic)) };
    let report = prove(&MetricSuite, &fresh, &mutants, &Options::default()).await;
    assert!(report.is_proven(), "{report:?}");
}

#[derive(Debug, PartialEq)]
struct Text(String);

impl ToWire for Text {
    fn to_wire(&self) -> String {
        format!("{}+", self.0)
    }
}

struct Refuses;
struct Grows;
struct Panics;

impl Specification for Refuses {
    type Met = Text;

    fn admit(&self, _wire: &str) -> Result<Text, Coded<GeoCode>> {
        Err(Coded::new(GeoCode::NotGeoJson))
    }
}

impl Specification for Grows {
    type Met = Text;

    fn admit(&self, wire: &str) -> Result<Text, Coded<GeoCode>> {
        if wire.len() > 1_000 {
            return Err(Coded::new(GeoCode::NotGeoJson));
        }
        Ok(Text(wire.to_owned()))
    }
}

impl Specification for Panics {
    type Met = Text;

    fn admit(&self, wire: &str) -> Result<Text, Coded<GeoCode>> {
        assert!(wire.len() < 1_000, "too long for this mutant");
        Err(Coded::new(GeoCode::NotGeoJson))
    }
}

#[tokio::test]
async fn every_specification_rule_can_fail() {
    let mutants: Vec<Box<dyn Mutant<SpecificationFixture>>> = vec![
        Box::new(Break {
            id: "refuses",
            fails: &["specification.admits-its-cases"],
            with: || SpecificationFixture::new(Refuses, &["x"]),
        }),
        Box::new(Break {
            id: "grows",
            fails: &["specification.round-trip"],
            with: || SpecificationFixture::new(Grows, &["x"]),
        }),
        Box::new(Break {
            id: "panics",
            fails: &["specification.survives-hostile-input"],
            with: || SpecificationFixture::new(Panics, &["x"]),
        }),
    ];
    let fresh = || Box::new(SpecificationFixture::new(Rfc5870, &["geo:1,2"]));
    let report = prove(&SpecificationSuite, &fresh, &mutants, &Options::default()).await;
    assert!(report.is_proven(), "{report:?}");
}
