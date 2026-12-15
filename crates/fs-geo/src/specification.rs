//! The one interface of the reading rules.
//!
//! Pattern: Specification – each rule of a standard over WGS 84 data is an object.

use crate::GeoCode;
use fs_kernel_types::coded::Coded;

/// Pattern: Specification – says whether a text from outside meets one rule; deviation: instead of yes it answers
/// with the object that was admitted (parse, don't validate). Kit: `fs_geo::kit::SpecificationSuite` (feature
/// `conformance`), run by every implementor.
pub trait Specification {
    /// What a text that meets the rule is.
    type Met;

    /// Admit a text as it came from the wire or a file.
    ///
    /// # Errors
    /// The part of the rule the text does not meet.
    fn admit(&self, wire: &str) -> Result<Self::Met, Coded<GeoCode>>;
}
