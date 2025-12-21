//! Dependency injection container (L4: Core - DI).
//!
//! Simple service locator pattern for dependency injection.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Dependency injection container.
#[derive(Clone)]
pub struct Container {
    services: Arc<RwLock<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>>,
}

impl Container {
    /// Create a new container.
    pub fn new() -> Self {
        Self {
            services: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// Register a service.
    pub fn register<T: Any + Send + Sync>(&self, service: T) {
        let type_id = TypeId::of::<T>();
        let mut services = self.services.write().unwrap();
        services.insert(type_id, Arc::new(service));
    }
    
    /// Resolve a service.
    pub fn resolve<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        let type_id = TypeId::of::<T>();
        let services = self.services.read().unwrap();
        
        services.get(&type_id).and_then(|service| {
            service.clone().downcast::<T>().ok()
        })
    }
    
    /// Check if a service is registered.
    pub fn contains<T: Any + Send + Sync>(&self) -> bool {
        let type_id = TypeId::of::<T>();
        let services = self.services.read().unwrap();
        services.contains_key(&type_id)
    }
    
    /// Clear all services.
    pub fn clear(&self) {
        let mut services = self.services.write().unwrap();
        services.clear();
    }
}

impl Default for Container {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for types that can be injected.
pub trait Injectable: Any + Send + Sync {
    /// Get dependencies from container.
    fn inject(container: &Container) -> Self
    where
        Self: Sized;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct MyService {
        value: i32,
    }

    #[test]
    fn test_container() {
        let container = Container::new();
        
        container.register(MyService { value: 42 });
        
        let service = container.resolve::<MyService>().unwrap();
        assert_eq!(service.value, 42);
    }

    #[test]
    fn test_missing_service() {
        let container = Container::new();
        assert!(container.resolve::<MyService>().is_none());
    }
}
