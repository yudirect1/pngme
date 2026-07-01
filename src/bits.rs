pub mod bit_check {
    pub fn is_bit_set(byte: u8, index: u8) -> bool {
        ((byte >> index) & 1) == 1 // `index` is the bit we want, >> shifts `index` to rightmost of `byte`, & masks the bit with 1
    }
}
