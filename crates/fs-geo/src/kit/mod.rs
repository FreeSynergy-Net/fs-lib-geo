//! The conformance kit of the two traits of this crate, on the shared frame `fs-conformance`. Feature
//! `conformance`; test equipment, never in a shipped program.
//!
//! Pattern: Strategy – one rule object per promise of a trait; every implementor runs the suite of its trait, and
//! mutants prove that each rule can fail.

mod code;
mod metric;
mod specification;
mod wire;

pub use code::GeoKitCode;
pub use metric::{MetricFixture, MetricSuite};
pub use specification::{SpecificationFixture, SpecificationSuite};
pub use wire::ToWire;
