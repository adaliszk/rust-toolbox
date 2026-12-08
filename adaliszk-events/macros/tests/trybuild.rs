// SPDX-FileCopyrightText: 2026, Ádám "AdaLiszk" Liszkai
// SPDX-License-Identifier: MIT

#[test]
fn event_macros_reject_invalid_usage()
{
    trybuild::TestCases::new().compile_fail("tests/examples/*.rs");
}
