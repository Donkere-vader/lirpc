use lirpc::transportable::Transportable;
use lirpc_macros::LiRpcType;

#[test]
fn test_basic_struct_with_named_fields_serialization_and_deserialization() {
    #[derive(LiRpcType, PartialEq, Eq, Debug)]
    struct MyStruct {
        num: u8,
        bool: bool,
    }

    let instance = MyStruct {
        num: 12,
        bool: true,
    };

    let serialized = instance.serialize_to_bytes();

    assert_eq!(serialized, vec![0b1100, 0b1]);

    let deserialized = MyStruct::deserialize_from_buffer(&serialized)
        .expect("Deserialization failed")
        .1;

    assert_eq!(instance, deserialized);
}

#[test]
fn test_basic_struct_with_unnamed_fields_serialization_and_deserialization() {
    #[derive(LiRpcType, PartialEq, Eq, Debug)]
    struct MyStruct(u8, bool);

    let instance = MyStruct(12, true);

    let serialized = instance.serialize_to_bytes();

    assert_eq!(serialized, vec![0b1100, 0b1]);

    let deserialized = MyStruct::deserialize_from_buffer(&serialized)
        .expect("Deserialization failed")
        .1;

    assert_eq!(instance, deserialized);
}

#[test]
fn test_basic_enum_serialization_and_deserialization() {
    #[derive(LiRpcType, PartialEq, Eq, Debug)]
    enum MyEnum {
        Num(u8),
        Bool(bool),
    }

    let instance_num = MyEnum::Num(12);
    let instance_bool = MyEnum::Bool(false);

    let serialized_num = instance_num.serialize_to_bytes();
    let serialized_bool = instance_bool.serialize_to_bytes();

    assert_eq!(serialized_num, vec![0, 0, 0, 0, 0, 0, 0, 0, 0b1100]);
    assert_eq!(serialized_bool, vec![1, 0, 0, 0, 0, 0, 0, 0, 0b0]);

    let deserialized_num = MyEnum::deserialize_from_buffer(&serialized_num)
        .expect("Deserialization failed")
        .1;
    let deserialized_bool = MyEnum::deserialize_from_buffer(&serialized_bool)
        .expect("Deserialization failed")
        .1;

    assert_eq!(instance_num, deserialized_num);
    assert_eq!(instance_bool, deserialized_bool);
}
