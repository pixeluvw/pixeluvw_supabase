use crate::schema::{OpenApiDocs, Property};
use convert_case::{Case, Casing};
use std::fmt::Write;

pub fn generate_rust_code(docs: &OpenApiDocs) -> String {
    let mut code = String::new();

    writeln!(code, "use serde::{{Serialize, Deserialize}};").unwrap();
    writeln!(code, "use pixeluvw_supabase::core::QueryBuilder;").unwrap();
    writeln!(code, "use chrono::{{DateTime, Utc}};").unwrap();
    writeln!(code, "use uuid::Uuid;").unwrap();
    writeln!(code).unwrap();

    for (name, def) in &docs.definitions {
        let struct_name = name.to_case(Case::Pascal);

        writeln!(code, "/// Table: {}", name).unwrap();
        writeln!(code, "#[derive(Debug, Clone, Serialize, Deserialize)]").unwrap();
        writeln!(code, "pub struct {} {{", struct_name).unwrap();

        if let Some(props) = &def.properties {
            for (prop_name, prop) in props {
                let mut rust_type = map_type(prop);

                // Check if field is required
                let is_required = if let Some(req) = &def.required {
                    req.contains(prop_name)
                } else {
                    false
                };

                if !is_required {
                    rust_type = format!("Option<{}>", rust_type);
                }

                let field_name = prop_name.to_case(Case::Snake);

                if field_name != *prop_name {
                    writeln!(code, "    #[serde(rename = \"{}\")]", prop_name).unwrap();
                }
                writeln!(code, "    pub {}: {},", field_name, rust_type).unwrap();
            }
        }

        writeln!(code, "}}").unwrap();
        writeln!(code).unwrap();

        writeln!(code, "impl {} {{", struct_name).unwrap();
        writeln!(code, "    pub fn table() -> &'static str {{").unwrap();
        writeln!(code, "        \"{}\"", name).unwrap();
        writeln!(code, "    }}").unwrap();
        writeln!(code, "}}").unwrap();
        writeln!(code).unwrap();
    }

    code
}

fn map_type(prop: &Property) -> String {
    match prop.type_.as_deref() {
        Some("integer") => "i64".to_string(),
        Some("number") => "f64".to_string(),
        Some("boolean") => "bool".to_string(),
        Some("string") => match prop.format.as_deref() {
            Some("date-time") => "DateTime<Utc>".to_string(),
            Some("uuid") => "Uuid".to_string(),
            _ => "String".to_string(),
        },
        _ => "serde_json::Value".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{Definition, Property};
    use std::collections::HashMap;

    #[test]
    fn test_generate_code() {
        let mut properties = HashMap::new();
        properties.insert(
            "id".to_string(),
            Property {
                type_: Some("integer".to_string()),
                format: Some("int8".to_string()),
                description: "ID".to_string(),
            },
        );
        properties.insert(
            "name".to_string(),
            Property {
                type_: Some("string".to_string()),
                format: None,
                description: "Name".to_string(),
            },
        );
        properties.insert(
            "created_at".to_string(),
            Property {
                type_: Some("string".to_string()),
                format: Some("date-time".to_string()),
                description: "Created At".to_string(),
            },
        );

        let mut definitions = HashMap::new();
        definitions.insert(
            "users".to_string(),
            Definition {
                type_: "object".to_string(),
                properties: Some(properties),
                required: Some(vec!["id".to_string()]), // ID is required
            },
        );

        let docs = OpenApiDocs { definitions };
        let code = generate_rust_code(&docs);

        // Debug print
        println!("{}", code);

        assert!(code.contains("pub struct Users {"));
        assert!(code.contains("pub id: i64,")); // Required
        assert!(code.contains("pub name: Option<String>,")); // Not required
        assert!(code.contains("pub created_at: Option<DateTime<Utc>>,")); // Not required + type mapping
        assert!(code.contains("pub fn table() -> &'static str {"));
        assert!(code.contains("\"users\""));
        assert!(code.contains("use chrono::{DateTime, Utc};"));
        assert!(code.contains("use uuid::Uuid;"));
    }
}
