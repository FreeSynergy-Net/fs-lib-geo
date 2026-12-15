//! The rules of [`Specification`].
//!
//! Pattern: Strategy – one rule object per promise, over a reader whose result type is hidden.

use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};

use async_trait::async_trait;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Suite, SuiteId, Verdict};

use super::{GeoKitCode, ToWire};
use crate::Specification;

/// What one reading of a text gave.
enum Trip {
    Refused,
    Stable,
    Changed,
}

/// Pattern: Adapter – any `Specification` without its result type.
trait Reader {
    fn trip(&self, wire: &str) -> Trip;
}

impl<S> Reader for S
where
    S: Specification,
    S::Met: ToWire + PartialEq + fmt::Debug,
{
    fn trip(&self, wire: &str) -> Trip {
        let Ok(met) = self.admit(wire) else {
            return Trip::Refused;
        };
        match self.admit(&met.to_wire()) {
            Ok(again) if again == met => Trip::Stable,
            _ => Trip::Changed,
        }
    }
}

/// The reader under test and texts it has to admit.
pub struct SpecificationFixture {
    reader: Box<dyn Reader>,
    admitted: Vec<String>,
}

impl SpecificationFixture {
    /// A reader with the texts (wire form) it has to admit.
    #[must_use]
    pub fn new<S>(specification: S, admitted: &[&str]) -> Self
    where
        S: Specification + 'static,
        S::Met: ToWire + PartialEq + fmt::Debug,
    {
        Self {
            reader: Box::new(specification),
            admitted: admitted.iter().map(|&text| text.to_owned()).collect(),
        }
    }
}

/// Texts made to hurt: deep nesting, numbers out of range, empty arrays, a megabyte of digits.
fn hostile() -> Vec<String> {
    let digits = "1".repeat(1 << 20);
    let nested = r#"{"type":"GeometryCollection","geometries":["#.repeat(5_000);
    let mut texts = vec![
        "[".repeat(100_000),
        format!("{nested}{}", "]}".repeat(5_000)),
        format!("geo:{digits},2"),
        format!("geo:1,2;u={digits}"),
        format!("geo:1,2{}", ";a".repeat(100_000)),
        format!(r#"{{"type":"Point","coordinates":[{digits},2]}}"#),
        "geo:1e400,0".to_owned(),
    ];
    for kind in [
        "Point",
        "MultiPoint",
        "LineString",
        "MultiLineString",
        "Polygon",
        "MultiPolygon",
    ] {
        for coordinates in ["[1e400,0]", "[]", "[[]]", "[[[]]]", "[[[[]]]]"] {
            let geometry = format!(r#"{{"type":"{kind}","coordinates":{coordinates}}}"#);
            texts.push(format!(r#"{{"type":"Feature","geometry":{geometry}}}"#));
            texts.push(geometry);
        }
    }
    texts
}

/// The suite every `Specification` runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct SpecificationSuite;

struct AdmitsItsCases;
struct RoundTrip;
struct SurvivesHostileInput;

#[async_trait(?Send)]
impl Rule<SpecificationFixture> for AdmitsItsCases {
    fn id(&self) -> RuleId {
        RuleId::new("specification.admits-its-cases")
    }

    async fn check(&self, fixture: &mut SpecificationFixture, _cx: &Cx) -> Verdict {
        let refused = |text: &String| matches!(fixture.reader.trip(text), Trip::Refused);
        // A fixture without a case proves nothing.
        let holds = !fixture.admitted.is_empty() && !fixture.admitted.iter().any(refused);
        GeoKitCode::Refused.unless(holds)
    }
}

#[async_trait(?Send)]
impl Rule<SpecificationFixture> for RoundTrip {
    fn id(&self) -> RuleId {
        RuleId::new("specification.round-trip")
    }

    async fn check(&self, fixture: &mut SpecificationFixture, _cx: &Cx) -> Verdict {
        let changed = |text: &String| matches!(fixture.reader.trip(text), Trip::Changed);
        GeoKitCode::RoundTrip.unless(!fixture.admitted.iter().any(changed))
    }
}

#[async_trait(?Send)]
impl Rule<SpecificationFixture> for SurvivesHostileInput {
    fn id(&self) -> RuleId {
        RuleId::new("specification.survives-hostile-input")
    }

    async fn check(&self, fixture: &mut SpecificationFixture, _cx: &Cx) -> Verdict {
        // What it admits of these must make the round trip as well.
        let holds = hostile().iter().all(|text| {
            let trip = catch_unwind(AssertUnwindSafe(|| fixture.reader.trip(text)));
            matches!(trip, Ok(Trip::Refused | Trip::Stable))
        });
        GeoKitCode::Panic.unless(holds)
    }
}

impl Suite<SpecificationFixture> for SpecificationSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("geo.specification")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<SpecificationFixture>>> {
        vec![
            Box::new(AdmitsItsCases),
            Box::new(RoundTrip),
            Box::new(SurvivesHostileInput),
        ]
    }
}
