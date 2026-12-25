//! Objects that are read by the names of their fields.

/// Lets types be read from an object only, and written as one. This is for formats that go with a
/// score, such as that of an instrument.
///
/// The reader that serde derives for a struct also takes a list of its values. What a list means
/// would then depend on the order of the fields in Rust, and the JSON Schema doesn't allow it.
///
/// Each type has to derive both `Deserialize` and `Serialize` with `#[serde(remote = "Self")]`,
/// which makes them functions of the type instead of implementations of the traits. See [*Deriving
/// De/Serialize for type in a different crate*](https://serde.rs/remote-derive.html).
#[macro_export]
macro_rules! objects {
    ($($object:ty),+ $(,)?) => {$(
        impl<'de> serde::Deserialize<'de> for $object {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                struct Object;

                impl<'de> serde::de::Visitor<'de> for Object {
                    type Value = $object;

                    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        f.write_str("an object")
                    }

                    fn visit_map<A: serde::de::MapAccess<'de>>(
                        self,
                        map: A,
                    ) -> Result<$object, A::Error> {
                        <$object>::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                    }
                }

                deserializer.deserialize_map(Object)
            }
        }

        impl serde::Serialize for $object {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                <$object>::serialize(self, serializer)
            }
        }
    )+};
}
