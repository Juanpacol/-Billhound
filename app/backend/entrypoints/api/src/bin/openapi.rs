//! Prints the OpenAPI document. Save it as contracts/openapi.json.

fn main() {
    print!("{}", billhound_api::openapi_json());
}
