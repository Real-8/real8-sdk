// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Real8:SDK
// SPDX-License-Identifier: Apache-2.0

//! # real8-floorplan-contracts
//!
//! Wire types for the Real8:Floorplan API: a detection model registry row
//! and its label set, a floorplan design under edit, and a recorded
//! detection. See `real8/design/real8-value-model-design.md` §3.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A detection model in the registry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Detector {
    /// Detector identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// Stable detector code (e.g. `efficientdet-lite0`).
    pub code: String,
    /// Model family the detector belongs to.
    pub model_family: String,
    /// Mean average precision recorded for the model.
    pub average_precision: f64,
    /// Storage key of the model artifact.
    pub model_object_key: String,
    /// Labels the detector can report.
    pub labels: Vec<String>,
    /// Whether the detector is active.
    pub active: bool,
}

/// A floorplan design under edit.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Design {
    /// Design identifier.
    pub id: Uuid,
    /// Owning tenant environment.
    pub env_id: Uuid,
    /// Design name.
    pub name: String,
    /// Boundary polygon as JSON.
    pub boundary: serde_json::Value,
    /// Room list as JSON.
    pub rooms: Vec<serde_json::Value>,
}

/// One recorded detection.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Detection {
    /// Detection identifier.
    pub id: Uuid,
    /// Design the detection belongs to.
    pub design_id: Uuid,
    /// Detector that produced the detection.
    pub detector_id: Uuid,
    /// Label reported by the detector.
    pub label: String,
    /// Normalized bounding box: `[x, y, width, height]` in 0..1.
    pub bounding_box: [f64; 4],
    /// Confidence in 0..1.
    pub confidence: f64,
}

/// A detector registration request.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DetectorRequest {
    /// Stable detector code.
    pub code: String,
    /// Model family.
    pub model_family: String,
    /// Mean average precision recorded for the model.
    pub average_precision: f64,
    /// Storage key of the model artifact.
    pub model_object_key: String,
    /// Labels the detector can report.
    pub labels: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detector_round_trips() {
        let detector = Detector {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            env_id: Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap(),
            code: "efficientdet-lite0".into(),
            model_family: "efficientdet_lite0".into(),
            average_precision: 0.262,
            model_object_key: "floorplan/models/0/model.tflite".into(),
            labels: vec!["door1".into(), "table1".into()],
            active: true,
        };
        let json = serde_json::to_string(&detector).unwrap();
        let back: Detector = serde_json::from_str(&json).unwrap();
        assert_eq!(back, detector);
    }

    #[test]
    fn detection_round_trips_with_bounding_box() {
        let detection = Detection {
            id: Uuid::parse_str("00000000-0000-0000-0000-000000000003").unwrap(),
            design_id: Uuid::parse_str("00000000-0000-0000-0000-000000000004").unwrap(),
            detector_id: Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap(),
            label: "bed".into(),
            bounding_box: [0.1, 0.2, 0.3, 0.4],
            confidence: 0.95,
        };
        let json = serde_json::to_string(&detection).unwrap();
        let back: Detection = serde_json::from_str(&json).unwrap();
        assert_eq!(back, detection);
    }
}
