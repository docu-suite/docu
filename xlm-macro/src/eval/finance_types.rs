#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum FinancialValueKind {
    Fv,
    Pmt,
    Pv,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TbillKind {
    Eq,
    Price,
    Yield,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DiscountSecurityKind {
    Disc,
    Intrate,
    PriceDisc,
    YieldDisc,
    Received,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CouponKind {
    DayBs,
    Days,
    DaysNc,
    Ncd,
    Num,
    Pcd,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BondPriceKind {
    Price,
    PriceMat,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BondYieldKind {
    Yield,
    YieldMat,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum OddCouponKind {
    FirstPrice,
    FirstYield,
    LastPrice,
    LastYield,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DurationKind {
    Macaulay,
    Modified,
}
