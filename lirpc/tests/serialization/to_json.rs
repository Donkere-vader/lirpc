use lirpc::transportable::Transportable;
use lirpc_macros::LiRpcType;
use pretty_assertions::assert_eq;

macro_rules! test_serialization_of_number_from_and_to_json {
    ($name:ident, $ty:ty, $value:literal) => {
        #[test]
        fn $name() {
            let value: $ty = $value;

            let serialized = value.serialize_to_json().unwrap();

            assert_eq!(serialized, stringify!($value));

            let deserialized = <$ty>::deserialize_from_json(&serialized).unwrap();

            assert_eq!(value, deserialized);
        }
    };
}

// the rustfmt::skip is to keep it on one line
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_positive_u8_from_and_to_json, u8, 12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_positive_i8_from_and_to_json, i8, 12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_negative_i8_from_and_to_json, i8, -12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_positive_u16_from_and_to_json, u16, 12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_positive_i16_from_and_to_json, i16, 12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_negative_i16_from_and_to_json, i16, -12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_positive_u32_from_and_to_json, u32, 12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_positive_i32_from_and_to_json, i32, 12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_negative_i32_from_and_to_json, i32, -12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_positive_u64_from_and_to_json, u64, 12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_positive_i64_from_and_to_json, i64, 12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_negative_i64_from_and_to_json, i64, -12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_positive_u128_from_and_to_json, u128, 12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_positive_i128_from_and_to_json, i128, 12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_negative_i128_from_and_to_json, i128, -12);
#[rustfmt::skip] test_serialization_of_number_from_and_to_json!(test_serialization_of_usize_from_and_to_json, usize, 12);

#[test]
fn test_serialization_of_boolean_from_and_to_json() {
    let value = false;

    let serialized = value.serialize_to_json().unwrap();

    assert_eq!(serialized, "false");

    let deserialized = bool::deserialize_from_json(&serialized).unwrap();

    assert_eq!(deserialized, value)
}

#[test]
fn test_serialization_of_option_some_from_and_to_json() {
    let value = Some(12);

    let serialized = value.serialize_to_json().unwrap();

    assert_eq!(serialized, r#"{"inner":[12],"type":"Some"}"#);

    let deserialized = <Option<u16>>::deserialize_from_json(&serialized).unwrap();

    assert_eq!(deserialized, value)
}

#[test]
fn test_serialization_of_option_none_from_and_to_json() {
    let value: Option<u16> = None;

    let serialized = value.serialize_to_json().unwrap();

    assert_eq!(serialized, r#"{"inner":[],"type":"None"}"#);

    let deserialized = <Option<u16>>::deserialize_from_json(&serialized).unwrap();

    assert_eq!(deserialized, value)
}

#[test]
fn test_serialization_of_result_ok_from_and_to_json() {
    let value: Result<u16, String> = Ok(12);

    let serialized = value.serialize_to_json().unwrap();

    assert_eq!(serialized, r#"{"inner":[12],"type":"Ok"}"#);

    let deserialized = <Result<u16, String>>::deserialize_from_json(&serialized).unwrap();

    assert_eq!(deserialized, value)
}

#[test]
fn test_serialization_of_tuple_from_and_to_json() {
    let value = (12, "Hello".to_string());

    let serialized = value.serialize_to_json().unwrap();

    assert_eq!(serialized, r#"[12,"Hello"]"#);

    let deserialized = <(u16, String)>::deserialize_from_json(&serialized).unwrap();

    assert_eq!(deserialized, value)
}

#[test]
fn test_serialization_of_vec_from_and_to_json() {
    let value = vec![12, 13, 14];

    let serialized = value.serialize_to_json().unwrap();

    assert_eq!(serialized, r#"[12,13,14]"#);

    let deserialized = <Vec<u16>>::deserialize_from_json(&serialized).unwrap();

    assert_eq!(deserialized, value)
}

#[test]
fn test_serialization_of_custom_enum_from_and_to_json_01() {
    #[derive(LiRpcType, PartialEq, Eq, Debug)]
    enum MyEnum {
        A(String),
        B { value: u32, is_something: bool },
    }

    let value = MyEnum::A("Hello there!".to_string());

    let serialized = value.serialize_to_json().unwrap();

    assert_eq!(serialized, r#"{"inner":["Hello there!"],"type":"A"}"#);

    let deserialized = MyEnum::deserialize_from_json(&serialized).unwrap();

    assert_eq!(deserialized, value)
}

#[test]
fn test_serialization_of_custom_enum_from_and_to_json_02() {
    #[derive(LiRpcType, PartialEq, Eq, Debug)]
    enum MyEnum {
        A(String),
        B { value: u32, is_something: bool },
    }

    let value = MyEnum::B {
        value: 12,
        is_something: false,
    };

    let serialized = value.serialize_to_json().unwrap();

    assert_eq!(
        serialized,
        r#"{"inner":{"is_something":false,"value":12},"type":"B"}"#
    );

    let deserialized = MyEnum::deserialize_from_json(&serialized).unwrap();

    assert_eq!(deserialized, value)
}

#[test]
fn test_serialization_of_custom_struct_from_and_to_json_01() {
    #[derive(LiRpcType, PartialEq, Eq, Debug)]
    struct MyStruct(String);

    let value = MyStruct("Hello, world!".to_string());

    let serialized = value.serialize_to_json().unwrap();

    assert_eq!(serialized, r#"["Hello, world!"]"#);

    let deserialized = MyStruct::deserialize_from_json(&serialized).unwrap();

    assert_eq!(deserialized, value)
}

#[test]
fn test_serialization_of_custom_struct_from_and_to_json_02() {
    #[derive(LiRpcType, PartialEq, Eq, Debug)]
    struct MyStruct {
        value: u32,
        is_value: bool,
    }

    let value = MyStruct {
        value: 12,
        is_value: false,
    };

    let serialized = value.serialize_to_json().unwrap();

    assert_eq!(serialized, r#"{"is_value":false,"value":12}"#);

    let deserialized = MyStruct::deserialize_from_json(&serialized).unwrap();

    assert_eq!(deserialized, value)
}
