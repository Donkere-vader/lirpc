#[cfg(feature = "chrono")]
use chrono::DateTime;
#[cfg(feature = "chrono")]
use serde::Deserialize;
use serde_json::json;
#[cfg(feature = "uuid")]
use uuid::Uuid;

#[derive(thiserror::Error, Debug)]
pub enum DeserializationError {
    #[error("Unexpected end of bytes")]
    UnexpectedEndOfBytes,
    #[error("Boolean deserialization failed: byte was not `0b0000_0000` or `0b0000_0001`")]
    InvalidBoolean,
    #[error("Error deserializing enum: invalid variant found")]
    InvalidEnumVariant,
    #[error("Error parsing json: {0}")]
    JsonParseError(#[from] serde_json::Error),
    #[error(
        "Found unexpected value when attempting to deserialize the unit type. Expected `[]`, found: {0}"
    )]
    UnexpectedValueFoundForUnit(serde_json::Value),
    #[error("Found unexpected value when attempting to deserialize. Expected {0}, found: {1}")]
    UnexpectedValueFound(String, serde_json::Value),
    #[error("Error deserializing, missing required field {0}")]
    MissingField(String),
    #[error("JSON array was shorter than tuple into which to deserialize")]
    UnexpectedEndOfTuple,
}

#[derive(thiserror::Error, Debug)]
pub enum SerializationError {
    #[error("Error serializing to json: {0}")]
    JsonParseError(#[from] serde_json::Error),
}

/// Types should implement this to be
/// serializable to the wire format (bytes)
///
pub trait Transportable
where
    Self: Sized,
{
    /// Serializes itself and appends the bytes to the buffer
    /// returns the amount of bytes written
    fn serialize_to_buffer(&self, buffer: &mut Vec<u8>) -> usize;

    /// Returns (bytes read, Self)
    ///
    /// The buffer should be given with the offset already applied.
    /// E.g. at the point of passing buffer to this function, the implementation
    /// of the trait can expect the next bytes to be the serialization of this type.
    fn deserialize_from_buffer(buffer: &[u8]) -> Result<(usize, Self), DeserializationError>;

    /// Serialize this type to a vector of bytes: `Vec<u8>`
    fn serialize_to_bytes(&self) -> Vec<u8> {
        let mut buffer = Vec::new();
        self.serialize_to_buffer(&mut buffer);
        buffer
    }

    fn serialize_to_json(&self) -> Result<String, SerializationError> {
        Ok(serde_json::to_string(&self.serialize_to_json_value()?)?)
    }

    fn serialize_to_json_value(&self) -> Result<serde_json::Value, SerializationError>;

    fn deserialize_from_json_value(json: serde_json::Value) -> Result<Self, DeserializationError>;

    fn deserialize_from_json(json: &str) -> Result<Self, DeserializationError> {
        let as_value: serde_json::Value = serde_json::from_str(json)?;

        Self::deserialize_from_json_value(as_value)
    }
}

macro_rules! impl_transportable_for_num_type {
    ($ty:ty) => {
        impl Transportable for $ty {
            fn serialize_to_buffer(&self, buffer: &mut Vec<u8>) -> usize {
                // using little endian as that is
                // what basically all modern processors use already
                buffer.extend(self.to_le_bytes());
                size_of::<Self>()
            }

            fn deserialize_from_buffer(
                buffer: &[u8],
            ) -> Result<(usize, $ty), DeserializationError> {
                let self_bytes: [u8; size_of::<Self>()] = buffer[..size_of::<Self>()]
                    .try_into()
                    .map_err(|_| DeserializationError::UnexpectedEndOfBytes)?;

                Ok((size_of::<Self>(), Self::from_le_bytes(self_bytes)))
            }

            fn serialize_to_json_value(&self) -> Result<serde_json::Value, SerializationError> {
                Ok(serde_json::to_value(self)?)
            }

            fn deserialize_from_json_value(
                json: serde_json::Value,
            ) -> Result<Self, DeserializationError> {
                Ok(serde_json::from_value(json)?)
            }
        }
    };
}

macro_rules! impl_default_serde_json_for_type {
    () => {
        fn serialize_to_json_value(&self) -> Result<serde_json::Value, SerializationError> {
            Ok(serde_json::to_value(self)?)
        }

        fn deserialize_from_json_value(
            json: serde_json::Value,
        ) -> Result<Self, DeserializationError> {
            Ok(serde_json::from_value(json)?)
        }
    };
}

impl_transportable_for_num_type!(u8);
impl_transportable_for_num_type!(u16);
impl_transportable_for_num_type!(u32);
impl_transportable_for_num_type!(u64);
impl_transportable_for_num_type!(u128);
impl_transportable_for_num_type!(i8);
impl_transportable_for_num_type!(i16);
impl_transportable_for_num_type!(i32);
impl_transportable_for_num_type!(i64);
impl_transportable_for_num_type!(i128);
impl_transportable_for_num_type!(usize);

impl Transportable for String {
    fn serialize_to_buffer(&self, buffer: &mut Vec<u8>) -> usize {
        let wrote = (self.len() as u64).serialize_to_buffer(buffer);
        buffer.extend(self.as_bytes());

        self.len() + wrote
    }

    fn deserialize_from_buffer(buffer: &[u8]) -> Result<(usize, Self), DeserializationError> {
        let (read, size) = u64::deserialize_from_buffer(buffer)?;
        let size = size as usize;
        let blob: &[u8] = buffer
            .get(read..(read + size))
            .ok_or(DeserializationError::UnexpectedEndOfBytes)?;

        Ok((
            size + read,
            // TODO: lossy is no proper error
            String::from_utf8_lossy(blob).to_string(),
        ))
    }

    impl_default_serde_json_for_type!();
}

impl Transportable for bool {
    fn serialize_to_buffer(&self, buffer: &mut Vec<u8>) -> usize {
        buffer.push(*self as u8);
        1
    }

    fn deserialize_from_buffer(buffer: &[u8]) -> Result<(usize, Self), DeserializationError> {
        let byte = buffer
            .first()
            .ok_or(DeserializationError::UnexpectedEndOfBytes)?;

        match byte {
            0 => Ok((1, false)),
            1 => Ok((1, true)),
            _ => Err(DeserializationError::InvalidBoolean),
        }
    }

    impl_default_serde_json_for_type!();
}

impl<T> Transportable for Box<T>
where
    T: Transportable,
{
    fn serialize_to_buffer(&self, buffer: &mut Vec<u8>) -> usize {
        T::serialize_to_buffer(self.as_ref(), buffer)
    }

    fn deserialize_from_buffer(buffer: &[u8]) -> Result<(usize, Self), DeserializationError> {
        let (size, inner) = T::deserialize_from_buffer(buffer)?;
        Ok((size, Box::new(inner)))
    }

    fn serialize_to_json_value(&self) -> Result<serde_json::Value, SerializationError> {
        (**self).serialize_to_json_value()
    }

    fn deserialize_from_json_value(json: serde_json::Value) -> Result<Self, DeserializationError> {
        Ok(Box::new(T::deserialize_from_json_value(json)?))
    }
}

impl<T> Transportable for Vec<T>
where
    T: Transportable,
{
    fn serialize_to_buffer(&self, buffer: &mut Vec<u8>) -> usize {
        let mut wrote = (self.len() as u64).serialize_to_buffer(buffer);

        for item in self.iter() {
            wrote += T::serialize_to_buffer(item, buffer);
        }

        wrote
    }

    fn deserialize_from_buffer(mut buffer: &[u8]) -> Result<(usize, Self), DeserializationError> {
        let (mut read, n_items) = u64::deserialize_from_buffer(buffer)?;
        let n_items = n_items as usize;
        buffer = forward_buffer(buffer, read)?;

        let mut vec = Self::with_capacity(n_items);
        for _ in 0..n_items {
            let (read_for_item, item) = T::deserialize_from_buffer(buffer)?;

            buffer = forward_buffer(buffer, read_for_item)?;
            read += read_for_item;
            vec.push(item);
        }

        Ok((read, vec))
    }

    fn serialize_to_json_value(&self) -> Result<serde_json::Value, SerializationError> {
        Ok(serde_json::Value::Array(
            self.iter()
                .map(Transportable::serialize_to_json_value)
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }

    fn deserialize_from_json_value(json: serde_json::Value) -> Result<Self, DeserializationError> {
        let array = match json {
            serde_json::Value::Array(a) => a,
            _ => {
                return Err(DeserializationError::UnexpectedValueFound(
                    "Array".to_string(),
                    json,
                ));
            }
        };

        array
            .into_iter()
            .map(T::deserialize_from_json_value)
            .collect::<Result<Vec<_>, _>>()
    }
}

impl<T, E> Transportable for Result<T, E>
where
    T: Transportable,
    E: Transportable,
{
    fn serialize_to_buffer(&self, buffer: &mut Vec<u8>) -> usize {
        match self {
            Ok(o) => 0u64.serialize_to_buffer(buffer) + o.serialize_to_buffer(buffer),
            Err(e) => 1u64.serialize_to_buffer(buffer) + e.serialize_to_buffer(buffer),
        }
    }

    fn deserialize_from_buffer(mut buffer: &[u8]) -> Result<(usize, Self), DeserializationError> {
        let (read, variant) = u64::deserialize_from_buffer(buffer)?;
        buffer = forward_buffer(buffer, read)?;

        match variant {
            0 => {
                let (read_inner, inner) = T::deserialize_from_buffer(buffer)?;
                Ok((read + read_inner, Self::Ok(inner)))
            }
            1 => {
                let (read_inner, inner) = E::deserialize_from_buffer(buffer)?;
                Ok((read + read_inner, Self::Err(inner)))
            }
            _ => Err(DeserializationError::InvalidEnumVariant),
        }
    }

    fn serialize_to_json_value(&self) -> Result<serde_json::Value, SerializationError> {
        match self {
            Ok(inner) => Ok(serde_json::to_value(
                json!({ "type": "Ok", "inner": [inner.serialize_to_json_value()?] }),
            )?),
            Err(inner) => Ok(json!({ "type": "Err", "inner": [inner.serialize_to_json_value()?] })),
        }
    }

    fn deserialize_from_json_value(json: serde_json::Value) -> Result<Self, DeserializationError> {
        let mut object = match json {
            serde_json::Value::Object(o) => o,
            _ => {
                return Err(DeserializationError::UnexpectedValueFound(
                    "Object".to_string(),
                    json,
                ));
            }
        };

        let key = match object.remove("type") {
            Some(serde_json::Value::String(s)) => s,
            Some(v) => {
                return Err(DeserializationError::UnexpectedValueFound(
                    "String".to_string(),
                    v,
                ));
            }
            None => return Err(DeserializationError::MissingField("type".to_string())),
        };

        let inner = object
            .remove("inner")
            .ok_or(DeserializationError::MissingField("inner".to_string()))?;

        match key.as_str() {
            "Ok" => Ok(Self::Ok(
                <Vec<T>>::deserialize_from_json_value(inner.clone())?
                    .pop()
                    .ok_or(DeserializationError::UnexpectedValueFound(
                        "Array[T]".to_string(),
                        inner,
                    ))?,
            )),
            "Err" => Ok(Self::Err(
                <Vec<E>>::deserialize_from_json_value(inner.clone())?
                    .pop()
                    .ok_or(DeserializationError::UnexpectedValueFound(
                        "Array[E]".to_string(),
                        inner,
                    ))?,
            )),
            _ => Err(DeserializationError::InvalidEnumVariant),
        }
    }
}

impl<T> Transportable for Option<T>
where
    T: Transportable,
{
    fn serialize_to_buffer(&self, buffer: &mut Vec<u8>) -> usize {
        match self {
            Some(s) => 0u64.serialize_to_buffer(buffer) + s.serialize_to_buffer(buffer),
            None => 1u64.serialize_to_buffer(buffer),
        }
    }

    fn deserialize_from_buffer(mut buffer: &[u8]) -> Result<(usize, Self), DeserializationError> {
        let (read, variant) = u64::deserialize_from_buffer(buffer)?;
        buffer = forward_buffer(buffer, read)?;

        match variant {
            0 => {
                let (read_inner, inner) = T::deserialize_from_buffer(buffer)?;
                Ok((read + read_inner, Self::Some(inner)))
            }
            1 => Ok((read, None)),
            _ => Err(DeserializationError::InvalidEnumVariant),
        }
    }

    fn serialize_to_json_value(&self) -> Result<serde_json::Value, SerializationError> {
        match self {
            Some(inner) => Ok(serde_json::to_value(
                json!({ "type": "Some", "inner": [inner.serialize_to_json_value()?] }),
            )?),
            None => Ok(json!({ "type": "None", "inner": [] })),
        }
    }

    fn deserialize_from_json_value(json: serde_json::Value) -> Result<Self, DeserializationError> {
        let mut object = match json {
            serde_json::Value::Object(o) => o,
            _ => {
                return Err(DeserializationError::UnexpectedValueFound(
                    "Object".to_string(),
                    json,
                ));
            }
        };

        let key = match object.remove("type") {
            Some(serde_json::Value::String(s)) => s,
            Some(v) => {
                return Err(DeserializationError::UnexpectedValueFound(
                    "String".to_string(),
                    v,
                ));
            }
            None => return Err(DeserializationError::MissingField("type".to_string())),
        };

        match key.as_str() {
            "Some" => match object.remove("inner") {
                Some(v) => Ok(Self::Some(
                    <Vec<T>>::deserialize_from_json_value(v.clone())?
                        .pop()
                        .ok_or(DeserializationError::UnexpectedValueFound(
                            "Array[T]".to_string(),
                            v,
                        ))?,
                )),
                None => Err(DeserializationError::MissingField("inner".to_string())),
            },
            "None" => Ok(Self::None),
            _ => Err(DeserializationError::InvalidEnumVariant),
        }
    }
}

impl Transportable for () {
    fn serialize_to_buffer(&self, _: &mut Vec<u8>) -> usize {
        0
    }

    fn deserialize_from_buffer(_: &[u8]) -> Result<(usize, Self), DeserializationError> {
        Ok((0, ()))
    }

    fn serialize_to_json_value(&self) -> Result<serde_json::Value, SerializationError> {
        Ok(serde_json::Value::Array(Vec::new()))
    }

    fn deserialize_from_json_value(json: serde_json::Value) -> Result<Self, DeserializationError> {
        if let serde_json::Value::Array(array) = &json
            && array.is_empty()
        {
            Ok(())
        } else {
            Err(DeserializationError::UnexpectedValueFoundForUnit(json))
        }
    }
}

macro_rules! impl_transportable_for_tuple {
    ($(($idx:tt $ty:ident)),+) => {
        impl< $($ty),+ > Transportable for ($($ty),+,)
        where
            $($ty: Transportable),+
        {
            fn serialize_to_buffer(&self, buffer: &mut Vec<u8>) -> usize {
                let mut wrote = 0;

                $( wrote += self.$idx.serialize_to_buffer(buffer); )+

                wrote
            }

            #[allow(clippy::collection_is_never_read)] // TODO: check if this `allow` is still needed
            fn deserialize_from_buffer(
                buffer: &[u8],
            ) -> Result<(usize, Self), DeserializationError> {
                let mut read = 0;

                let tuple = ($( {
                    let (read_extra, val) = $ty::deserialize_from_buffer(buffer.get(read..).ok_or(DeserializationError::UnexpectedEndOfBytes)?)?;
                    read += read_extra;
                    val
                }, )+);

                Ok((read, tuple))
            }

            fn serialize_to_json_value(&self) -> Result<serde_json::Value, SerializationError> {
                Ok(serde_json::Value::Array(vec![
                    $( self.$idx.serialize_to_json_value()?, )+
                ]))
            }

            fn deserialize_from_json_value(json: serde_json::Value) -> Result<Self, DeserializationError> {
                let mut array: Vec<serde_json::Value> = match json {
                    serde_json::Value::Array(a) => a,
                    _ => return Err(DeserializationError::UnexpectedValueFound("Array".to_string(), json)),
                };

                Ok((
                    $( $ty::deserialize_from_json_value(array.remove(0))?, )+
                ))
            }
        }
    };
}

impl_transportable_for_tuple!((0 T0));
impl_transportable_for_tuple!((0 T0), (1 T1));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2), (3 T3));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2), (3 T3), (4 T4));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5), (6 T6));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5), (6 T6), (7 T7));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5), (6 T6), (7 T7), (8 T8));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5), (6 T6), (7 T7), (8 T8), (9 T9));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5), (6 T6), (7 T7), (8 T8), (9 T9), (10 T10));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5), (6 T6), (7 T7), (8 T8), (9 T9), (10 T10), (11 T11));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5), (6 T6), (7 T7), (8 T8), (9 T9), (10 T10), (11 T11), (12 T12));
impl_transportable_for_tuple!((0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5), (6 T6), (7 T7), (8 T8), (9 T9), (10 T10), (11 T11), (12 T12), (13 T13));
impl_transportable_for_tuple!(
    (0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5), (6 T6), (7 T7), (8 T8), (9 T9), (10 T10), (11 T11), (12 T12), (13 T13), (14 T14)
);
impl_transportable_for_tuple!(
    (0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5), (6 T6), (7 T7), (8 T8), (9 T9), (10 T10), (11 T11), (12 T12), (13 T13), (14 T14), (15 T15)
);
impl_transportable_for_tuple!(
    (0 T0), (1 T1), (2 T2), (3 T3), (4 T4), (5 T5), (6 T6), (7 T7), (8 T8), (9 T9), (10 T10), (11 T11), (12 T12), (13 T13), (14 T14), (15 T15), (16 T16)
);

pub fn forward_buffer(buffer: &[u8], amount: usize) -> Result<&[u8], DeserializationError> {
    buffer
        .get(amount..)
        .ok_or(DeserializationError::UnexpectedEndOfBytes)
}

#[cfg(feature = "uuid")]
impl Transportable for Uuid {
    fn serialize_to_buffer(&self, _buffer: &mut Vec<u8>) -> usize {
        todo!()
    }

    fn deserialize_from_buffer(_buffer: &[u8]) -> Result<(usize, Self), DeserializationError> {
        todo!()
    }

    impl_default_serde_json_for_type!();
}

#[cfg(feature = "chrono")]
impl<T: chrono::TimeZone> Transportable for DateTime<T>
where
    Self: for<'de> Deserialize<'de>,
{
    fn serialize_to_buffer(&self, _buffer: &mut Vec<u8>) -> usize {
        todo!()
    }

    fn deserialize_from_buffer(_buffer: &[u8]) -> Result<(usize, Self), DeserializationError> {
        todo!()
    }

    impl_default_serde_json_for_type!();
}

#[cfg(test)]
mod tests {
    use crate::transportable::Transportable;

    macro_rules! test_to_from_buffer_for_num {
        ($func_name:ident, $ty:ty) => {
            #[test]
            fn $func_name() {
                let value: $ty = 12;

                let mut buffer = Vec::new();
                let _wrote = value.serialize_to_buffer(&mut buffer);
                let (read, deserialized_value) =
                    <$ty>::deserialize_from_buffer(&buffer).expect("Failed to deserialize");

                assert_eq!(read, size_of::<$ty>());
                assert_eq!(value, deserialized_value);
            }
        };
    }

    test_to_from_buffer_for_num!(test_to_from_buffer_for_u8, u8);
    test_to_from_buffer_for_num!(test_to_from_buffer_for_u16, u16);
    test_to_from_buffer_for_num!(test_to_from_buffer_for_u32, u32);
    test_to_from_buffer_for_num!(test_to_from_buffer_for_u64, u64);
    test_to_from_buffer_for_num!(test_to_from_buffer_for_u128, u128);
    test_to_from_buffer_for_num!(test_to_from_buffer_for_i8, i8);
    test_to_from_buffer_for_num!(test_to_from_buffer_for_i16, i16);
    test_to_from_buffer_for_num!(test_to_from_buffer_for_i32, i32);
    test_to_from_buffer_for_num!(test_to_from_buffer_for_i64, i64);
    test_to_from_buffer_for_num!(test_to_from_buffer_for_i128, i128);

    #[test]
    fn test_to_from_buffer_for_string() {
        let value: String = "Hello, world! 🌏".to_string();

        let mut buffer = Vec::new();
        let _wrote = value.serialize_to_buffer(&mut buffer);
        let (read, deserialized_value) =
            String::deserialize_from_buffer(&buffer).expect("Failed to deserialize");

        assert_eq!(read, size_of::<u64>() + value.len());
        assert_eq!(value, deserialized_value);
    }

    #[test]
    fn test_to_from_buffer_for_bool() {
        let value: bool = true;

        let mut buffer = Vec::new();
        let _wrote = value.serialize_to_buffer(&mut buffer);
        let (read, deserialized_value) =
            bool::deserialize_from_buffer(&buffer).expect("Failed to deserialize");

        assert_eq!(read, 1);
        assert_eq!(value, deserialized_value);
    }

    #[test]
    fn test_to_from_buffer_for_box() {
        let value: Box<Vec<u16>> = Box::new(vec![1, 2, 3]);

        let mut buffer = Vec::new();
        let _wrote = value.serialize_to_buffer(&mut buffer);
        let (read, deserialized_value) =
            Box::<Vec<u16>>::deserialize_from_buffer(&buffer).expect("Failed to deserialize");

        assert_eq!(read, size_of::<u64>() + value.len() * size_of::<u16>());
        assert_eq!(value, deserialized_value);
    }

    #[test]
    fn test_to_from_buffer_for_vec() {
        let value: Vec<u16> = vec![1, 2, 3];

        let mut buffer = Vec::new();
        let _wrote = value.serialize_to_buffer(&mut buffer);
        let (read, deserialized_value) =
            <Vec<u16>>::deserialize_from_buffer(&buffer).expect("Failed to deserialize");

        assert_eq!(read, size_of::<u64>() + value.len() * size_of::<u16>());
        assert_eq!(value, deserialized_value);
    }

    #[test]
    fn test_to_from_buffer_for_result() {
        let value: Result<bool, String> = Ok(true);

        let mut buffer = Vec::new();
        let _wrote = value.serialize_to_buffer(&mut buffer);
        let (read, deserialized_value) = <Result<bool, String>>::deserialize_from_buffer(&buffer)
            .expect("Failed to deserialize");

        assert_eq!(read, size_of::<u64>() + size_of::<bool>());
        assert_eq!(value, deserialized_value);
    }

    #[test]
    fn test_to_from_buffer_for_option() {
        let str = "Hello, world!".to_string();
        let value: Option<String> = Some(str.to_string());

        let mut buffer = Vec::new();
        let _wrote = value.serialize_to_buffer(&mut buffer);
        let (read, deserialized_value) =
            <Option<String>>::deserialize_from_buffer(&buffer).expect("Failed to deserialize");

        assert_eq!(read, 2 * size_of::<u64>() + str.len());
        assert_eq!(value, deserialized_value);
    }

    #[test]
    /// To make sure the return type of deserialize_from_buffer is not changed
    #[allow(clippy::unit_cmp)]
    fn test_to_from_buffer_for_unit() {
        let value = ();

        let mut buffer = Vec::new();
        let _wrote = value.serialize_to_buffer(&mut buffer);
        let (read, deserialized_value) =
            <()>::deserialize_from_buffer(&buffer).expect("Failed to deserialize");

        assert_eq!(read, 0);
        assert_eq!(value, deserialized_value);
    }

    #[test]
    fn test_to_from_buffer_for_tuple() {
        let value = (8, "Hello, world!".to_string());

        let mut buffer = Vec::new();
        let _wrote = value.serialize_to_buffer(&mut buffer);
        let (read, deserialized_value) =
            <(i32, String)>::deserialize_from_buffer(&buffer).expect("Failed to deserialize");

        assert_eq!(read, 25);
        assert_eq!(value, deserialized_value);
    }
}
