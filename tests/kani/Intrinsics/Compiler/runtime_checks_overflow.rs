// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

#![feature(core_intrinsics)]

#[kani::proof]
fn overflow_checks_enabled() {
    assert!(core::intrinsics::overflow_checks());
}
