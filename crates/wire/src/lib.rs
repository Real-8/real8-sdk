// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Real8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # real8-wire
//!
//! Shared normalization rules used by every Real8 service: postal code
//! normalization, the postal prefix tiers an appraisal matches at, the
//! address digest a place is keyed by, and the accuracy tier vocabulary.
//!
//! Keeping these pure functions in one crate means the listings service, the
//! geo service and the valuation service cannot drift apart on how an address
//! or a postal code is reduced. See `real8/DESIGN.md` §3 and
//! `real8/design/real8-value-model-design.md` §2.

use sha2::{Digest, Sha256};

/// The accuracy tier an appraisal reports for the prefix that matched.
///
/// A tier of [`AccuracyTier::None`] means no regression row matched; the
/// estimate is zero and the tier says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AccuracyTier {
    /// No postal prefix matched.
    None = 0,
    /// Four-character prefix matched.
    Reduced = 1,
    /// Five-character prefix matched.
    ForwardSortation = 2,
    /// Full six-character prefix matched.
    Full = 3,
}

impl AccuracyTier {
    /// The numeric tier as stored and sent on the wire.
    #[must_use]
    pub fn code(self) -> i32 {
        self as i32
    }

    /// Convert a stored numeric tier back into the enum.
    #[must_use]
    pub fn from_code(code: i32) -> Self {
        match code {
            3 => Self::Full,
            2 => Self::ForwardSortation,
            1 => Self::Reduced,
            _ => Self::None,
        }
    }
}

/// Reduce a postal code to its uppercase alphanumeric form.
///
/// Spaces, punctuation and lowercase letters are stripped or folded so a
/// postal code written "m5v 2t6" and "M5V2T6" resolve to one key.
#[must_use]
pub fn normalize_postal_code(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// The three postal prefixes an appraisal tries, most specific first.
///
/// `None` when the normalized postal code is shorter than six characters -
/// a partial postal code is not a postal code.
#[must_use]
pub fn postal_prefixes(input: &str) -> Option<[String; 3]> {
    let normalized = normalize_postal_code(input);
    if normalized.len() != 6 {
        return None;
    }
    Some([
        normalized.clone(),
        normalized[..5].to_string(),
        normalized[..4].to_string(),
    ])
}

/// Reduce an address to a stable digest.
///
/// The digest is the SHA-256 of the lowercase, whitespace-collapsed address
/// text. Two listings that write the same address differently produce one
/// digest and therefore one place.
#[must_use]
pub fn address_digest(address: &str) -> String {
    let normalized = address
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    let mut hasher = Sha256::new();
    hasher.update(normalized.as_bytes());
    hex::encode(hasher.finalize())
}

/// Build the stable place index from coordinates and a listing identifier.
///
/// The index is a sortable string so places order by position. Coordinates
/// are scaled to hundred-millionths to keep eight decimal digits.
#[must_use]
pub fn place_index(latitude: f64, longitude: f64, id: &str) -> String {
    let lat = (latitude * 100_000_000.0).round() as i64;
    let lng = (longitude * 100_000_000.0).round() as i64;
    format!("{lat}|{lng}|{id}")
}

/// The value an appraisal must accept for the ratio of tax to square footage.
///
/// The band keeps an implausible input - a tax far below or far above the
/// square footage it covers - from producing a confident but meaningless
/// estimate.
#[must_use]
pub fn within_band(value: f64, low: f64, high: f64) -> bool {
    value >= low && value <= high
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn postal_normalization_folds_case_and_strips_separators() {
        assert_eq!(normalize_postal_code("m5v 2t6"), "M5V2T6");
        assert_eq!(normalize_postal_code("M5V-2T6"), "M5V2T6");
    }

    #[test]
    fn postal_prefixes_are_most_specific_first() {
        let prefixes = postal_prefixes("m5v 2t6").expect("six characters");
        assert_eq!(prefixes, ["M5V2T6", "M5V2T", "M5V2"]);
    }

    #[test]
    fn a_partial_postal_code_has_no_prefixes() {
        assert!(postal_prefixes("M5V").is_none());
        assert!(postal_prefixes("M5V2T60").is_none());
    }

    #[test]
    fn address_digest_is_stable_across_spacing_and_case() {
        let a = address_digest("12 King  Street West");
        let b = address_digest("12 king street west");
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
    }

    #[test]
    fn different_addresses_have_different_digests() {
        assert_ne!(
            address_digest("12 King Street"),
            address_digest("14 King Street")
        );
    }

    #[test]
    fn accuracy_tier_round_trips() {
        for tier in [
            AccuracyTier::None,
            AccuracyTier::Reduced,
            AccuracyTier::ForwardSortation,
            AccuracyTier::Full,
        ] {
            assert_eq!(AccuracyTier::from_code(tier.code()), tier);
        }
        assert_eq!(AccuracyTier::from_code(99), AccuracyTier::None);
    }

    #[test]
    fn place_index_is_stable_and_sortable() {
        let a = place_index(43.653226, -79.383184, "abc");
        let b = place_index(43.653226, -79.383184, "abc");
        assert_eq!(a, b);
        assert!(a.starts_with("4365322600|-7938318400|"));
    }

    #[test]
    fn band_bounds_are_inclusive() {
        assert!(within_band(1.0, 1.0, 5.0));
        assert!(within_band(5.0, 1.0, 5.0));
        assert!(!within_band(0.5, 1.0, 5.0));
    }
}
