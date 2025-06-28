//! This module contains functions used to perform calculations related to device configurations.

use aqlib::schemas::devices::demultiplexer::Demultiplexer;

/// Returns the maximum allowed output num for the given [Demultiplexer].
pub fn get_max_output_num(demultiplexer: &Demultiplexer) -> u16 {
    let select_pin_count = demultiplexer.select_pin_nums.len() as u32;
    if select_pin_count == 0 {
        return 0;
    }
    let base: u16 = 2;
    base.pow(select_pin_count)
}
