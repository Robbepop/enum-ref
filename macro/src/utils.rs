use crate::derive::Mutability;

/// Extension methods for [`struct@syn::Attribute`].
pub trait AttributeExt {
    /// Returns `true` if the [`struct@syn::Attribute`] is a Rust `#[repr(uN)]` attribute.
    fn is_repr_attribute(&self) -> bool;

    /// Returns `true` if the [`struct@syn::Attribute`] is the helper (`enum_ref` or `enum_mut`) attribute.
    fn is_helper_attribute(&self, mutability:Mutability) -> bool;
}

impl AttributeExt for syn::Attribute {
    fn is_repr_attribute(&self) -> bool {
        self.path().is_ident("repr")
    }

    fn is_helper_attribute(&self, mutable: Mutability) -> bool {
        self.path().is_ident(match mutable {
            Mutability::Ref => "enum_ref",
            Mutability::Mut => "enum_mut",
        })
    }
}
