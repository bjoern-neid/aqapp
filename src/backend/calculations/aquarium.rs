//! This module contains functions used to perform calculations related to aquarium instances.

/// Returns the volume in liters of an aquarium with the given dimensions in centimeters.
pub fn dimensions_cm_to_liters(length: f32, width: f32, height: f32) -> f32 {
    length * width * height / 1000.0
}
