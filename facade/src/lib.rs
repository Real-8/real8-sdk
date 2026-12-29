// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Real8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # real8 - Real8 workspace namespace facade
//!
//! Every Real8 crate is named `real8::{leaf}` and is imported through this
//! facade; service-scoped contract crates nest under their service module.
//! The facade carries no platform knowledge the other way: `sentin8` never
//! references real8.
//!
//! ## Quick start
//!
//! ```no_run
//! use real8::wire::{address_digest, postal_prefixes};
//! let digest = address_digest("12 King Street, Toronto");
//! let prefixes = postal_prefixes("m5v 2t6");
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Real8:Accounts - person records and the personal workspace.
pub mod accounts {
    pub use real8_accounts_contracts as contracts;
}

/// Real8:MLS - the board metadata registry.
pub mod mls {
    pub use real8_mls_contracts as contracts;
}

/// Real8:Listings - normalized listing records.
pub mod listings {
    pub use real8_listings_contracts as contracts;
}

/// Real8:Valuation - regression model and appraisals.
pub mod valuation {
    pub use real8_valuation_contracts as contracts;
}

/// Real8:Floorplan - detection model registry and detections.
pub mod floorplan {
    pub use real8_floorplan_contracts as contracts;
}

/// Real8:Geo - the geocoded place index.
pub mod geo {
    pub use real8_geo_contracts as contracts;
}

/// Shared normalization rules: postal prefixes, address digests, accuracy tiers.
pub mod wire {
    pub use real8_wire::*;
}
