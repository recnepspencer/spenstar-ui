/// Button height and padding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Size {
    /// Dense, 28 points tall.
    Xs,
    /// Compact, 32 points tall.
    Sm,
    /// Standard, 36 points tall.
    #[default]
    Md,
    /// Large, 44 points tall.
    Lg,
}

impl Size {
    /// Height, horizontal padding, icon edge, and label size in points.
    pub(super) fn dimensions(self) -> (f32, f32, f32, f32) {
        match self {
            Self::Xs => (28., 11., 14., 13.),
            Self::Sm => (32., 12., 14., 13.),
            Self::Md => (36., 14., 16., 14.),
            Self::Lg => (44., 18., 20., 15.),
        }
    }
}
