// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

#[kani::proof]
fn positive_out_of_range_saturates_to_u8_max() {
    let x: f32 = kani::any();
    kani::assume(x > 300.0 && x < 400.0);
    let y: u8 = x as u8;
    assert_eq!(y, u8::MAX);
}

#[kani::proof]
fn negative_out_of_range_saturates_to_i8_min() {
    let x: f32 = kani::any();
    kani::assume(x > -400.0 && x < -300.0);
    let y: i8 = x as i8;
    assert_eq!(y, i8::MIN);
}

#[kani::proof]
fn negative_out_of_range_saturates_to_u8_zero() {
    let x: f32 = kani::any();
    kani::assume(x > -400.0 && x < -300.0);
    let y: u8 = x as u8;
    assert_eq!(y, 0);
}

#[kani::proof]
fn nan_saturates_to_zero() {
    let x: f32 = kani::any();
    kani::assume(x.is_nan());
    let y: i32 = x as i32;
    assert_eq!(y, 0);
}
