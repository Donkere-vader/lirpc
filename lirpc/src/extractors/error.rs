use serde_json::json;

use crate::{
    translatable::{Translatable, Type},
    transportable::{DeserializationError, SerializationError, Transportable},
};

#[derive(thiserror::Error, Debug)]
pub enum LiRpcExtractorError {
    #[error("Error deserializing payload: {0}")]
    DeserializationError(#[from] DeserializationError),
}

impl Translatable for LiRpcExtractorError {
    fn get_type() -> Type {
        Type::TypeRef("LiRpcExtractorError".to_string(), Vec::new())
    }
}

impl Transportable for LiRpcExtractorError {
    fn serialize_to_buffer(&self, _buffer: &mut Vec<u8>) -> usize {
        todo!()
    }

    fn deserialize_from_buffer(
        _buffer: &[u8],
    ) -> Result<(usize, Self), crate::transportable::DeserializationError> {
        todo!()
    }

    fn serialize_to_json_value(&self) -> Result<serde_json::Value, SerializationError> {
        Ok(match self {
            LiRpcExtractorError::DeserializationError(deserialization_error) => {
                json!({ "code": "DESERIALIZATION_ERROR", "message": format!("{deserialization_error}") })
            }
        })
    }

    fn deserialize_from_json_value(_json: serde_json::Value) -> Result<Self, DeserializationError> {
        todo!()
    }
}
