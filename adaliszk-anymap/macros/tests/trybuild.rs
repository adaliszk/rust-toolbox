// SPDX-FileCopyrightText: 2026, Ádám "AdaLiszk" Liszkai
// SPDX-License-Identifier: MIT

#[test]
fn resolvable_derive_rejects_invalid_usage()
{
    trybuild::TestCases::new().compile_fail("tests/examples/*.rs");
}
