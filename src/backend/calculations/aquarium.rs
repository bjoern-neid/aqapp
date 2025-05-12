pub fn dimensions_cm_to_liters(length: f32, width: f32, height: f32) -> f32 {
    length * width * height / 1000.0
}
