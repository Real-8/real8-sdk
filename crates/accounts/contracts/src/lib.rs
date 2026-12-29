// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Real8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # real8-accounts-contracts
//!
//! Wire types for the Real8:Accounts HTTP API: person records, their
//! license status, and the personal workspace collections (favorites,
//! comparables, saved search layouts). See `real8-accounts/DESIGN.md` §4.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Registration status of a person record.
pub const STATUS_SUBMITTED: &str = "submitted";
/// Registration status: the record was updated after submission.
pub const STATUS_UPDATED: &str = "updated";
/// Registration status: the person was verified and registered.
pub const STATUS_REGISTERED: &str = "registered";
/// Registration status: review is in progress.
pub const STATUS_IN_PROGRESS: &str = "in_progress";
/// Registration status: the person is suspended.
pub const STATUS_SUSPENDED: &str = "suspended";

/// A person record as returned by the person reads.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Person {
    /// Person identifier (the Auth subject when the record came from a sign-in).
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// Display name.
    pub full_name: String,
    /// Contact email.
    pub email: String,
    /// Phone number, when supplied.
    pub phone: Option<String>,
    /// Business name.
    pub business_name: String,
    /// Street address, when supplied.
    pub address: Option<String>,
    /// Registration status.
    pub status: String,
    /// Licence or role keys the person holds.
    pub role_keys: Vec<String>,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// A favorite listing reference.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Favorite {
    /// Listing index the person saved.
    pub listing_index: String,
    /// When the listing was saved.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// A comparable group: a named set of listing indices.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Comparable {
    /// Group name.
    pub name: String,
    /// Listing indices in the group.
    pub listing_indices: Vec<String>,
}

/// A saved search layout.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchLayout {
    /// Layout name.
    pub name: String,
    /// The saved query as JSON.
    pub query: serde_json::Value,
}

/// Person create or update request.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PersonRequest {
    /// Display name.
    pub full_name: String,
    /// Contact email.
    pub email: String,
    /// Phone number, when supplied.
    pub phone: Option<String>,
    /// Business name.
    pub business_name: String,
    /// Street address, when supplied.
    pub address: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn person_round_trips() {
        let person = Person {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            full_name: "Ada Example".into(),
            email: "ada@example.com".into(),
            phone: None,
            business_name: "Example Realty".into(),
            address: Some("12 King Street".into()),
            status: STATUS_SUBMITTED.into(),
            role_keys: vec!["registered".into()],
            created_at: chrono::DateTime::parse_from_rfc3339("2026-01-15T10:30:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
        };
        let json = serde_json::to_string(&person).unwrap();
        let back: Person = serde_json::from_str(&json).unwrap();
        assert_eq!(back, person);
    }

    #[test]
    fn comparable_round_trips() {
        let comparable = Comparable {
            name: "King Street".into(),
            listing_indices: vec!["T1001".into(), "T1002".into()],
        };
        let json = serde_json::to_string(&comparable).unwrap();
        let back: Comparable = serde_json::from_str(&json).unwrap();
        assert_eq!(back, comparable);
    }
}
