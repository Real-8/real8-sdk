// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Real8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # real8-listings-contracts
//!
//! Wire types for the Real8:Listings API: the normalized listing record,
//! its address, the agent and office records it references, and the change
//! event payload the listing service publishes. See `real8-listings/DESIGN.md`
//! §3-§4.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Listing transaction kind.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TransactionKind {
    /// Listing for sale.
    Sale,
    /// Listing for lease.
    Lease,
}

/// Listing lifecycle status.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ListingStatus {
    /// Actively listed.
    Active,
    /// Sold or leased.
    Closed,
    /// Suspended.
    Suspended,
    /// Terminated.
    Terminated,
    /// Expired.
    Expired,
}

/// A normalized listing record.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Listing {
    /// Listing identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// Board that supplied the listing.
    pub board_id: Uuid,
    /// Resource class the listing belongs to.
    pub class_id: Uuid,
    /// The board's own index, prefixed by the board prefix (e.g. `T1001`).
    pub index: String,
    /// Transaction kind.
    pub transaction: TransactionKind,
    /// Lifecycle status.
    pub status: ListingStatus,
    /// Formatted address.
    pub address: String,
    /// Address digest used by the place index.
    pub address_digest: String,
    /// List price in minor units, when published.
    pub price: Option<i64>,
    /// Bedroom count, when reported.
    pub bedrooms: Option<i32>,
    /// Bathroom count, when reported.
    pub bathrooms: Option<f64>,
    /// Interior living area in square feet, when reported.
    pub living_area: Option<i32>,
    /// Property tax reported for the listing, when published.
    pub tax: Option<i64>,
    /// Digest of the raw payload the listing was normalized from.
    pub digest: String,
    /// Object key of the stored raw payload.
    pub raw_object_key: Option<String>,
    /// Last update timestamp reported by the board.
    pub updated_at: chrono::DateTime<chrono::Utc>,
    /// Listing expiry timestamp, when reported.
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// The event payload published when a listing changes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListingChanged {
    /// Listing identifier.
    pub listing_id: Uuid,
    /// Board that supplied the listing.
    pub board_id: Uuid,
    /// The board's listing index.
    pub index: String,
    /// Formatted address.
    pub address: String,
    /// Address digest.
    pub address_digest: String,
    /// Postal code when reported by the listing.
    pub postal_code: Option<String>,
    /// Last update timestamp.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Listing create or update request.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListingRequest {
    /// Board identifier.
    pub board_id: Uuid,
    /// Class identifier.
    pub class_id: Uuid,
    /// the board's own index.
    pub index: String,
    /// Transaction kind.
    pub transaction: TransactionKind,
    /// Lifecycle status.
    pub status: ListingStatus,
    /// Formatted address.
    pub address: String,
    /// List price in minor units, when published.
    pub price: Option<i64>,
    /// Property tax reported for the listing, when published.
    pub tax: Option<i64>,
    /// Interior living area in square feet, when reported.
    pub living_area: Option<i32>,
    /// Raw payload, stored as an object when supplied.
    pub raw: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_round_trips() {
        let listing = Listing {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            board_id: Uuid::parse_str("00000000-0000-0000-0000-000000000003").unwrap(),
            class_id: Uuid::parse_str("00000000-0000-0000-0000-000000000004").unwrap(),
            index: "T1001".into(),
            transaction: TransactionKind::Sale,
            status: ListingStatus::Active,
            address: "12 King Street, Toronto, ON".into(),
            address_digest: "00".repeat(32),
            price: Some(750_000_00),
            bedrooms: Some(3),
            bathrooms: Some(2.0),
            living_area: Some(1800),
            tax: Some(4200),
            digest: "11".repeat(32),
            raw_object_key: None,
            updated_at: chrono::DateTime::parse_from_rfc3339("2026-01-15T10:30:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
            expires_at: None,
        };
        let json = serde_json::to_string(&listing).unwrap();
        let back: Listing = serde_json::from_str(&json).unwrap();
        assert_eq!(back, listing);
    }

    #[test]
    fn enums_serialize_snake_case() {
        assert_eq!(
            serde_json::to_string(&TransactionKind::Lease).unwrap(),
            "\"lease\""
        );
        assert_eq!(
            serde_json::to_string(&ListingStatus::Terminated).unwrap(),
            "\"terminated\""
        );
    }
}
