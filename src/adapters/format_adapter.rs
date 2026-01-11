use casino_core::prelude::*;
use crate::error::BridgeError;

/// Adapter for converting between different data formats
pub trait FormatAdapter<T, U> {
    /// Convert from type T to type U
    fn adapt(&self, input: T) -> Result<U, BridgeError>;
    
    /// Get the name of this adapter
    fn name(&self) -> &str;
}

/// JSON format adapter
pub struct JsonAdapter;

impl JsonAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl FormatAdapter<DataFrame, String> for JsonAdapter {
    fn adapt(&self, input: DataFrame) -> Result<String, BridgeError> {
        use casino_core::debug_feature;
        
        debug_feature!("Converting DataFrame to JSON");
        
        // Convert DataFrame to JSON string
        input.write_json(std::io::Cursor::new(Vec::new()))
            .map_err(|e| BridgeError::ConversionError(format!("JSON conversion failed: {}", e)))?;
            
        // This is a simplified implementation
        Ok("{}".to_string()) // Placeholder
    }

    fn name(&self) -> &str {
        "JsonAdapter"
    }
}

/// CSV format adapter
pub struct CsvAdapter {
    include_headers: bool,
}

impl CsvAdapter {
    pub fn new() -> Self {
        Self {
            include_headers: true,
        }
    }

    pub fn without_headers(mut self) -> Self {
        self.include_headers = false;
        self
    }
}

impl FormatAdapter<DataFrame, String> for CsvAdapter {
    fn adapt(&self, input: DataFrame) -> Result<String, BridgeError> {
        use casino_core::debug_feature;
        
        debug_feature!("Converting DataFrame to CSV (headers: {})", self.include_headers);
        
        let mut buffer = Vec::new();
        let mut cursor = std::io::Cursor::new(&mut buffer);
        
        input.write_csv(&mut cursor, CsvWriteOptions::default())
            .map_err(|e| BridgeError::ConversionError(format!("CSV conversion failed: {}", e)))?;
            
        String::from_utf8(buffer)
            .map_err(|e| BridgeError::ConversionError(format!("UTF-8 conversion failed: {}", e)))
    }

    fn name(&self) -> &str {
        "CsvAdapter"
    }
}

/// Parquet format adapter
pub struct ParquetAdapter;

impl ParquetAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl FormatAdapter<DataFrame, Vec<u8>> for ParquetAdapter {
    fn adapt(&self, mut input: DataFrame) -> Result<Vec<u8>, BridgeError> {
        use casino_core::debug_feature;
        
        debug_feature!("Converting DataFrame to Parquet bytes");
        
        let mut buffer = Vec::new();
        let cursor = std::io::Cursor::new(&mut buffer);
        
        input.write_parquet(cursor, ParquetWriteOptions::default())
            .map_err(|e| BridgeError::ConversionError(format!("Parquet conversion failed: {}", e)))?;
            
        Ok(buffer)
    }

    fn name(&self) -> &str {
        "ParquetAdapter"
    }
}

/// Registry for format adapters
pub struct AdapterRegistry {
    adapters: std::collections::HashMap<String, Box<dyn std::any::Any>>,
}

impl AdapterRegistry {
    pub fn new() -> Self {
        Self {
            adapters: std::collections::HashMap::new(),
        }
    }

    pub fn register<T: 'static>(&mut self, name: String, adapter: T) {
        self.adapters.insert(name, Box::new(adapter));
    }

    pub fn get<T: 'static>(&self, name: &str) -> Option<&T> {
        self.adapters.get(name)?.downcast_ref::<T>()
    }

    pub fn with_defaults() -> Self {
        let mut registry = Self::new();
        registry.register("json".to_string(), JsonAdapter::new());
        registry.register("csv".to_string(), CsvAdapter::new());
        registry.register("parquet".to_string(), ParquetAdapter::new());
        registry
    }
}

impl Default for AdapterRegistry {
    fn default() -> Self {
        Self::with_defaults()
    }
}