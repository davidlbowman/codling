/// Who could be calling a function.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reach {
    /// Only this repo, by name.
    Private,
    /// Possibly other projects too.
    Public,
    /// Something we cannot see, such as a framework or a trait.
    #[default]
    Hidden,
}

impl Reach {
    pub(super) fn private_if(is_private: bool) -> Self {
        if is_private {
            Self::Private
        } else {
            Self::Public
        }
    }
}
