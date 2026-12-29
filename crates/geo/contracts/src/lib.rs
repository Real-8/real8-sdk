// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Real8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # real8-geo-contracts
//!
//! Wire types for the Real8:Geo API: the geocoded place record keyed by an
//! address digest, the resolve request and the coordinate search result.
//! See `real8-geo/DESIGN.md` §3.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A geocoded place.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Place {
    /// Place identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// Digest of the normalized address.
    pub address_digest: String,
    /// Formatted address.
    pub address: String,
    /// Country code, when resolved.
    pub country: Option<String>,
    /// Province or state code, when resolved.
    pub province: Option<String>,
    /// Municipality, when resolved.
    pub municipality: Option<String>,
    /// Postal code, when resolved.
    pub postal_code: Option<String>,
    /// Latitude in decimal degrees.
    pub latitude: f64,
    /// Longitude in decimal degrees.
    pub longitude: f64,
    /// Geohash of the coordinates.
    pub geohash: String,
    /// Stable sortable index derived from coordinates and the digest.
    pub place_index: String,
}

/// An address resolve request.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResolveRequest {
    /// Address text to resolve.
    pub address: String,
    /// Postal code, when the caller already knows it.
    pub postal_code: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn place_round_trips() {
        let place = Place {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            address_digest: "00".repeat(32),
            address: "12 King Street, Toronto, ON".into(),
            country: Some("CA".into()),
            province: Some("ON".into()),
            municipality: Some("Toronto".into()),
            postal_code: Some("M5V2T6".into()),
            latitude: 43.648_7,
            longitude: -79.381_8,
            geohash: "dpz83".into(),
            place_index: "4364870000|-7938180000|00".into(),
        };
        let json = serde_json::to_string(&place).unwrap();
        let back: Place = serde_json::from_str(&json).unwrap();
        assert_eq!(back, place);
    }
}
