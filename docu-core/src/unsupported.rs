use serde::{Deserialize, Serialize};

/// Machine-readable marker for known-but-not-yet-supported document features.
///
/// These records are emitted when analysis can identify the missing capability
/// precisely enough for callers and strict tests to track it without scraping
/// warning text.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct UnsupportedFeature {
    pub location: String,
    pub feature: String,
    pub detail: String,
}

impl UnsupportedFeature {
    pub fn new(
        location: impl Into<String>,
        feature: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            location: location.into(),
            feature: feature.into(),
            detail: detail.into(),
        }
    }
}
