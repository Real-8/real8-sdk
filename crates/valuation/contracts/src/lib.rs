// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Real8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # real8-valuation-contracts
//!
//! Wire types for the Real8:Valuation API: the regression rows an appraisal
//! is scored by, the appraisal request and result, and the finance settings
//! a user's mortgage calculator reads. See
//! `real8/design/real8-value-model-design.md` §2.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A regression row for one postal prefix.
///
/// The estimate is `intercept + slope * value`; the slope and intercept for
/// sale estimation differ from those for lease estimation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Regression {
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// Postal prefix this row matches (full, five-character or four-character).
    pub prefix: String,
    /// Model version the row belongs to.
    pub model_version: i32,
    /// Sale slope.
    pub sale_slope: f64,
    /// Sale intercept.
    pub sale_intercept: f64,
    /// Lease slope.
    pub lease_slope: f64,
    /// Lease intercept.
    pub lease_intercept: f64,
}

/// An appraisal request.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppraisalRequest {
    /// Postal code the user supplied.
    pub postal_code: String,
    /// Property tax value.
    pub tax: f64,
    /// Interior living area in square feet.
    pub square_feet: f64,
}

/// An appraisal result.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Appraisal {
    /// Appraisal identifier.
    pub id: Uuid,
    /// Estimated sale value, or zero when no prefix matched.
    pub sale: f64,
    /// Estimated lease value, or zero when no prefix matched.
    pub lease: f64,
    /// Accuracy tier of the sale estimate (3 exact, 2 five-character,
    /// 1 four-character, 0 no match).
    pub sale_accuracy: i32,
    /// Accuracy tier of the lease estimate.
    pub lease_accuracy: i32,
    /// Prefix that matched, when one did.
    pub matched_prefix: Option<String>,
    /// When the appraisal was recorded.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// A user's mortgage calculator settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FinanceSettings {
    /// Upfront payment amount.
    pub upfront: f64,
    /// Monthly payment, when computed.
    pub monthly: Option<f64>,
    /// Annual interest rate as a fraction.
    pub rate: f64,
    /// Term in months.
    pub term: i32,
    /// Minimum down payment as a percentage.
    pub minimum: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Regression {
        Regression {
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            prefix: "M5V2T".into(),
            model_version: 1,
            sale_slope: 5.5,
            sale_intercept: 120_000.0,
            lease_slope: 1.2,
            lease_intercept: 900.0,
        }
    }

    #[test]
    fn regression_round_trips() {
        let regression = sample();
        let json = serde_json::to_string(&regression).unwrap();
        let back: Regression = serde_json::from_str(&json).unwrap();
        assert_eq!(back, regression);
    }

    #[test]
    fn appraisal_round_trips_with_no_match_tier_zero() {
        let appraisal = Appraisal {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            sale: 0.0,
            lease: 0.0,
            sale_accuracy: 0,
            lease_accuracy: 0,
            matched_prefix: None,
            created_at: chrono::DateTime::parse_from_rfc3339("2026-01-15T10:30:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
        };
        let json = serde_json::to_string(&appraisal).unwrap();
        let back: Appraisal = serde_json::from_str(&json).unwrap();
        assert_eq!(back.sale_accuracy, 0);
        assert_eq!(back, appraisal);
    }
}
