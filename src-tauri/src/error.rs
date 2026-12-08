#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Name cannot be empty")]
    EmptyTitle,
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}