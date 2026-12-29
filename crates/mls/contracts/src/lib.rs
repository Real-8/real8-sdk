// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Real8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # real8-mls-contracts
//!
//! Wire types for the Real8:MLS registry: boards, the metadata tree beneath
//! a board (resources, classes, fields), and the board feed descriptor. The
//! feed descriptor carries a credential REFERENCE only. See
//! `real8-mls/DESIGN.md` §3.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The feed kind a board speaks.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FeedKind {
    /// RETS 1.7 board feed.
    Rets,
    /// DDF board feed.
    Ddf,
}

/// A board as returned by the board reads.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Board {
    /// Board identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// Board code (e.g. the prefix used in listing indices).
    pub code: String,
    /// Human-readable board name.
    pub name: String,
    /// Feed kind the board speaks.
    pub feed_kind: FeedKind,
    /// Feed endpoint URL.
    pub feed_url: String,
    /// Secret reference for the feed credential.
    pub credential_ref: String,
    /// Whether the board is active.
    pub active: bool,
    /// Creation timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// A resource declared by a board.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Resource {
    /// Resource identifier.
    pub id: Uuid,
    /// Board the resource belongs to.
    pub board_id: Uuid,
    /// Resource code as the board names it.
    pub code: String,
    /// Whether the resource is active.
    pub active: bool,
}

/// A class declared by a resource.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Class {
    /// Class identifier.
    pub id: Uuid,
    /// Resource the class belongs to.
    pub resource_id: Uuid,
    /// Class code as the board names it.
    pub code: String,
    /// Whether the class is active.
    pub active: bool,
}

/// A field declared by a class.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Field {
    /// Field system name as the board names it.
    pub system_name: String,
    /// Field standard name.
    pub standard_name: String,
    /// Visible label.
    pub visible_name: String,
    /// Storage type the board reports.
    pub field_type: String,
    /// Whether the field repeats.
    pub repeating: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_round_trips_with_feed_kind() {
        let board = Board {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            code: "T".into(),
            name: "Toronto".into(),
            feed_kind: FeedKind::Rets,
            feed_url: "https://rets.example.invalid/login".into(),
            credential_ref: "backend://boards/toronto".into(),
            active: true,
            created_at: chrono::DateTime::parse_from_rfc3339("2026-01-15T10:30:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
        };
        let json = serde_json::to_string(&board).unwrap();
        let back: Board = serde_json::from_str(&json).unwrap();
        assert_eq!(back, board);
    }

    #[test]
    fn feed_kind_serializes_lowercase() {
        assert_eq!(serde_json::to_string(&FeedKind::Rets).unwrap(), "\"rets\"");
        assert_eq!(serde_json::to_string(&FeedKind::Ddf).unwrap(), "\"ddf\"");
    }
}
