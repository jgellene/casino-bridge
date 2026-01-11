use casino_core::prelude::*;
use crate::error::BridgeError;
use std::collections::HashMap;

/// Core bridge trait for data transformation between formats
pub trait DataBridge {
    type Input;
    type Output;
    type Config;

    /// Transform data from input format to output format
    fn bridge(&self, input: Self::Input, config: &Self::Config) -> Result<Self::Output, BridgeError>;
    
    /// Validate input data before transformation
    fn validate_input(&self, input: &Self::Input) -> Result<(), BridgeError>;
    
    /// Get supported input formats
    fn supported_inputs(&self) -> Vec<String>;
    
    /// Get supported output formats
    fn supported_outputs(&self) -> Vec<String>;
}

/// Bridge registry for managing multiple bridge implementations
#[derive(Debug, Default)]
pub struct BridgeRegistry {
    bridges: HashMap<String, Box<dyn BridgeProvider>>,
}

impl BridgeRegistry {
    /// Create a new bridge registry
    pub fn new() -> Self {
        Self {
            bridges: HashMap::new(),
        }
    }

    /// Register a bridge provider
    pub fn register<T>(&mut self, name: String, bridge: T) 
    where 
        T: BridgeProvider + 'static 
    {
        self.bridges.insert(name, Box::new(bridge));
    }

    /// Get a bridge by name
    pub fn get_bridge(&self, name: &str) -> Option<&dyn BridgeProvider> {
        self.bridges.get(name).map(|b| b.as_ref())
    }

    /// List all registered bridges
    pub fn list_bridges(&self) -> Vec<String> {
        self.bridges.keys().cloned().collect()
    }

    /// Create default registry with built-in bridges
    pub fn with_defaults() -> Self {
        use casino_core::debug_feature;
        
        let mut registry = Self::new();
        
        // Register built-in bridges
        registry.register("dataframe".to_string(), DataFrameBridge::new());
        registry.register("candles".to_string(), CandleBridge::new());
        registry.register("polygon".to_string(), PolygonBridge::new());
        
        debug_feature!("Created bridge registry with {} bridges", registry.bridges.len());
        registry
    }
}

/// Bridge provider trait for creating specific bridge instances
pub trait BridgeProvider {
    /// Create a new bridge instance
    fn create_bridge(&self) -> Box<dyn std::any::Any>;
    
    /// Get bridge metadata
    fn metadata(&self) -> BridgeMetadata;
}

/// Bridge metadata
#[derive(Debug, Clone)]
pub struct BridgeMetadata {
    pub name: String,
    pub version: String,
    pub description: String,
    pub supported_formats: Vec<String>,
}

/// Configuration for bridge operations
#[derive(Debug, Clone)]
pub struct BridgeConfig {
    pub source_format: String,
    pub target_format: String,
    pub validation_enabled: bool,
    pub preserve_metadata: bool,
    pub batch_size: Option<usize>,
    pub options: HashMap<String, String>,
}

impl Default for BridgeConfig {
    fn default() -> Self {
        Self {
            source_format: "auto".to_string(),
            target_format: "dataframe".to_string(),
            validation_enabled: true,
            preserve_metadata: true,
            batch_size: Some(10000),
            options: HashMap::new(),
        }
    }
}

impl BridgeConfig {
    /// Create a new bridge config
    pub fn new(source: String, target: String) -> Self {
        Self {
            source_format: source,
            target_format: target,
            ..Default::default()
        }
    }

    /// Add an option
    pub fn with_option(mut self, key: String, value: String) -> Self {
        self.options.insert(key, value);
        self
    }

    /// Set batch size
    pub fn with_batch_size(mut self, size: usize) -> Self {
        self.batch_size = Some(size);
        self
    }

    /// Disable validation
    pub fn without_validation(mut self) -> Self {
        self.validation_enabled = false;
        self
    }
}