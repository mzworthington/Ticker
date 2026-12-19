use serde_json::Value;
use sky_protocol::{SkyPayload, LONDON_DIRECTION_WIRE};

const OPENAPI_YAML: &str = include_str!("../../../docs/sky/openapi/sky-api.yaml");

#[test]
fn every_openapi_success_example_deserializes_as_sky_payload() {
    let root: Value = serde_yaml::from_str(OPENAPI_YAML).unwrap_or(Value::Null);
    let examples = root
        .pointer("/paths/~1/get/responses/200/content/application~1json/examples")
        .and_then(Value::as_object);
    assert!(examples.is_some(), "openapi examples missing");
    if let Some(examples) = examples {
        for (name, example) in examples {
            let value = example.get("value").cloned().unwrap_or(Value::Null);
            let parsed: Result<SkyPayload, _> = serde_json::from_value(value);
            assert!(parsed.is_ok(), "{name} failed to deserialize");
            if name == "emptySky" {
                assert!(parsed.is_ok_and(|payload| payload.is_empty_sky()));
            }
        }
    }
    let london = root
        .pointer("/components/schemas/LondonDirection/enum")
        .and_then(Value::as_array);
    assert!(london.is_some(), "london enum missing");
    let london = london.cloned().unwrap_or_default();
    let openapi: Vec<&str> = london.iter().filter_map(Value::as_str).collect();
    assert_eq!(openapi, LONDON_DIRECTION_WIRE.to_vec());
}
