// SPDX-FileCopyrightText: 2026, Ádám "AdaLiszk" Liszkai
// SPDX-License-Identifier: MIT

pub type RenderResult<OUT, ERR> = Result<OUT, ERR>;

pub trait Signal<TYPE: Clone>
{
    fn set(value: TYPE) -> TYPE;
    fn get() -> TYPE;
}