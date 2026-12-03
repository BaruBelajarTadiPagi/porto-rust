use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Contact {
    #[env("CONTACT_EMAIL", default = "hello@example.com")]
    pub recipient: String,
}
