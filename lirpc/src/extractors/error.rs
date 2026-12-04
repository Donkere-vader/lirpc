use crate::{
    translatable::{Translatable, Type},
    transportable::{DeserializationError, Transportable},
};

#[derive(thiserror::Error, Debug)]
pub enum LiRpcExtractorError {
    #[error("Error deserializing payload: {0}")]
    DeserializationError(#[from] DeserializationError),
}

impl Translatable for LiRpcExtractorError {
    fn get_type() -> Type {
        Type::TypeRef("LiRpcExtractorError".to_string())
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
}
