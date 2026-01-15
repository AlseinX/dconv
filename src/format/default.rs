// Default YAML format implementation

use crate::core::{Entry, Table};
use crate::format::Format;
use anyhow::Context;

/// Default YAML format handler
///
/// Format: YAML with codes as property names
/// - Each code maps to a list of values
/// - Weights are serialized as YAML tags (e.g., !w100 "value")
/// - Supports both weights and multiple values
pub struct DefaultFormat;

impl Format for DefaultFormat {
    fn name(&self) -> &str {
        "default"
    }

    fn read(&self, reader: &mut dyn std::io::Read, _encoding: &str) -> anyhow::Result<Table> {
        let mut table = Table::new();

        // Read YAML content
        let mut buffer = Vec::new();
        reader.read_to_end(&mut buffer)
            .context("Failed to read YAML data")?;

        let content = String::from_utf8(buffer)
            .context("YAML data is not valid UTF-8")?;

        // Parse YAML
        let yaml_value: serde_yaml::Value = serde_yaml::from_str(&content)
            .context("Failed to parse YAML")?;

        // Process YAML mapping
        if let serde_yaml::Value::Mapping(mapping) = yaml_value {
            for (code_key, value_value) in mapping.iter() {
                // Get code string
                let code = if let serde_yaml::Value::String(s) = code_key {
                    s.clone()
                } else {
                    return Err(anyhow::anyhow!("Invalid YAML: code key must be a string"));
                };

                // Parse value(s)
                let entries = match value_value {
                    serde_yaml::Value::String(s) => {
                        // Single value without weight tag
                        vec![Entry::new(s.clone(), None)?]
                    }
                    serde_yaml::Value::Tagged(tagged) => {
                        // Single value with weight tag (e.g., !w100 "value")
                        let weight = parse_weight_tag(&tagged.tag)?;
                        if let serde_yaml::Value::String(s) = &tagged.value {
                            vec![Entry::new(s.clone(), Some(weight))?]
                        } else {
                            return Err(anyhow::anyhow!("Invalid YAML: tagged value must be a string"));
                        }
                    }
                    serde_yaml::Value::Sequence(seq) => {
                        // Multiple values
                        let mut entries = Vec::new();
                        for item in seq {
                            match item {
                                serde_yaml::Value::String(s) => {
                                    entries.push(Entry::new(s.clone(), None)?);
                                }
                                serde_yaml::Value::Tagged(tagged) => {
                                    let weight = parse_weight_tag(&tagged.tag)?;
                                    if let serde_yaml::Value::String(s) = &tagged.value {
                                        entries.push(Entry::new(s.clone(), Some(weight))?);
                                    } else {
                                        return Err(anyhow::anyhow!("Invalid YAML: tagged value must be a string"));
                                    }
                                }
                                _ => {
                                    return Err(anyhow::anyhow!("Invalid YAML: sequence values must be strings or tagged strings"));
                                }
                            }
                        }
                        entries
                    }
                    _ => {
                        return Err(anyhow::anyhow!("Invalid YAML: value must be string or sequence"));
                    }
                };

                table.entry(code).or_insert_with(Vec::new).extend(entries);
            }
        }

        Ok(table)
    }

    fn write(&self, table: &Table, writer: &mut dyn std::io::Write, _encoding: &str) -> anyhow::Result<()> {
        // Convert table to YAML-serializable format
        let yaml_data = to_yaml_map(table)?;

        // Serialize to YAML string
        let yaml_string = serde_yaml::to_string(&yaml_data)
            .context("Failed to serialize table to YAML")?;

        // Write output
        writeln!(writer, "{}", yaml_string)
            .context("Failed to write YAML output")?;

        Ok(())
    }
}

/// Parse weight from YAML tag (e.g., "!w100" -> 100)
fn parse_weight_tag(tag: &serde_yaml::value::Tag) -> anyhow::Result<u64> {
    let tag_str = tag.to_string();
    if !tag_str.starts_with("!w") {
        return Err(anyhow::anyhow!("Invalid weight tag format: expected !w<weight>, got {}", tag_str));
    }

    let weight_str = &tag_str[2..]; // Skip "!w"
    weight_str.parse::<u64>()
        .with_context(|| format!("Failed to parse weight from tag: {}", tag_str))
}

/// Convert Table to YAML-serializable format
///
/// This formats entries as YAML with weights as tags (e.g., !w100 "中")
/// Single unweighted values are plain strings, multiple values are sequences
fn to_yaml_map(table: &Table) -> anyhow::Result<serde_yaml::Mapping> {
    let mut map = serde_yaml::Mapping::new();

    for (code, entries) in table.iter() {
        let code_key = serde_yaml::Value::String(code.clone());

        if entries.len() == 1 {
            // Single entry - serialize as tagged string or plain string
            let entry = &entries[0];
            let value = if let Some(weight) = entry.weight {
                // Create tagged value with weight (e.g., !w100 "中")
                let tag = serde_yaml::value::Tag::new(format!("!w{}", weight));
                let tagged_value = serde_yaml::value::TaggedValue {
                    tag,
                    value: serde_yaml::Value::String(entry.value.clone()),
                };
                serde_yaml::Value::Tagged(Box::new(tagged_value))
            } else {
                // Plain string without tag
                serde_yaml::Value::String(entry.value.clone())
            };
            map.insert(code_key, value);
        } else {
            // Multiple entries - serialize as sequence with tagged values
            let seq: serde_yaml::Sequence = entries.iter()
                .map(|entry| {
                    if let Some(weight) = entry.weight {
                        let tag = serde_yaml::value::Tag::new(format!("!w{}", weight));
                        let tagged_value = serde_yaml::value::TaggedValue {
                            tag,
                            value: serde_yaml::Value::String(entry.value.clone()),
                        };
                        serde_yaml::Value::Tagged(Box::new(tagged_value))
                    } else {
                        serde_yaml::Value::String(entry.value.clone())
                    }
                })
                .collect();

            map.insert(code_key, serde_yaml::Value::Sequence(seq));
        }
    }

    Ok(map)
}
