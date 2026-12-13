pub mod password_confirmation;
pub mod password_reset_links;
pub mod password_resets;
pub mod registrations;
pub mod sessions;
pub mod verification;

/// The `passwordrules` hint for password managers, matching the `password` validation rule.
pub const PASSWORD_RULES: &str = "minlength: 8;";
