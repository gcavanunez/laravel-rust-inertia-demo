use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Demo {
    /// Whether to show the demos that send `QUERY` requests. Not every host accepts the method yet.
    #[env("DEMO_QUERY_METHOD", default = true)]
    pub query_method: bool,
}
