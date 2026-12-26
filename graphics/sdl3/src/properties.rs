#![allow(missing_docs)]
//! Safe SDL3 property bag wrapper.

use crate::error::{get_error, Error};
use std::error;
use std::ffi::{CStr, CString, NulError};
use std::fmt;
use std::ptr;
use std::str::Utf8Error;

pub use crate::sdl3_properties::PropertyType;

pub type SDL_PropertiesID = crate::sdl3_properties::PropertiesID;

/// Errors returned by property operations.
#[derive(Debug)]
pub enum PropertiesError {
    ArgumentError(NulError),
    StringError(Utf8Error),
    NullPointer,
    SdlError(Error),
}

impl fmt::Display for PropertiesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return match self {
            PropertiesError::ArgumentError(error) => write!(f, "Argument error: {error}"),
            PropertiesError::StringError(error) => write!(f, "String error: {error}"),
            PropertiesError::NullPointer => write!(f, "Null pointer"),
            PropertiesError::SdlError(error) => write!(f, "SDL error: {error}"),
        };
    }
}

impl error::Error for PropertiesError {
    fn description(&self) -> &str {
        return match self {
            PropertiesError::ArgumentError(_) => "argument error",
            PropertiesError::StringError(_) => "string error",
            PropertiesError::NullPointer => "null pointer",
            PropertiesError::SdlError(error) => &error.0,
        };
    }
}

/// An owned or borrowed SDL property set.
#[derive(Clone)]
pub struct Properties {
    internal: SDL_PropertiesID,
    constant: bool,
}

impl fmt::Debug for Properties {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f
            .debug_struct("Properties")
            .field("internal", &self.internal.0)
            .field("constant", &self.constant)
            .finish();
    }
}

fn property_name(name: &str) -> Result<CString, PropertiesError> {
    return match CString::new(name) {
        Ok(value) => Ok(value),
        Err(error) => Err(PropertiesError::ArgumentError(error)),
    };
}

impl Properties {
    /// Creates a new property set.
    #[doc(alias = "SDL_CreateProperties")]
    pub fn new() -> Result<Properties, PropertiesError> {
        let internal = unsafe { crate::sdl3_properties::CreateProperties() };
        if internal.0 == 0 {
            return Err(PropertiesError::SdlError(get_error()));
        }
        return Ok(Properties {
            internal,
            constant: false,
        });
    }

    /// Returns the raw property set identifier.
    pub fn raw(&self) -> SDL_PropertiesID {
        return self.internal;
    }

    /// Wraps an existing property identifier.
    pub fn from_ll(props: SDL_PropertiesID) -> Properties {
        return Properties {
            internal: props,
            constant: false,
        };
    }

    /// Wraps a property identifier that must not be destroyed.
    pub fn const_from_ll(props: SDL_PropertiesID) -> Properties {
        return Properties {
            internal: props,
            constant: true,
        };
    }

    /// Wraps the global SDL properties.
    #[doc(alias = "SDL_GetGlobalProperties")]
    pub fn global() -> Result<Properties, PropertiesError> {
        let internal = unsafe { crate::sdl3_properties::GetGlobalProperties() };
        if internal.0 == 0 {
            return Err(PropertiesError::SdlError(get_error()));
        }
        return Ok(Properties {
            internal,
            constant: true,
        });
    }

    /// Locks the property set.
    #[doc(alias = "SDL_LockProperties")]
    pub fn lock(&mut self) -> Result<(), PropertiesError> {
        let ok = unsafe { crate::sdl3_properties::LockProperties(self.internal) };
        if !ok {
            return Err(PropertiesError::SdlError(get_error()));
        }
        return Ok(());
    }

    /// Unlocks the property set.
    #[doc(alias = "SDL_UnlockProperties")]
    pub fn unlock(&mut self) {
        unsafe {
            crate::sdl3_properties::UnlockProperties(self.internal);
        }
        return;
    }

    /// Returns true when the property exists.
    #[doc(alias = "SDL_HasProperty")]
    pub fn contains(&self, name: &str) -> Result<bool, PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return Ok(unsafe { crate::sdl3_properties::HasProperty(self.internal, c_name.as_ptr()) });
    }

    /// Returns the type of a property.
    #[doc(alias = "SDL_GetPropertyType")]
    pub fn get_type(&self, name: &str) -> Result<PropertyType, PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return Ok(unsafe {
            crate::sdl3_properties::GetPropertyType(self.internal, c_name.as_ptr())
        });
    }

    /// Gets a string property.
    #[doc(alias = "SDL_GetStringProperty")]
    pub fn get_string(&self, name: &str, default: &str) -> Result<String, PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let c_default = match property_name(default) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let value = unsafe {
            crate::sdl3_properties::GetStringProperty(
                self.internal,
                c_name.as_ptr(),
                c_default.as_ptr(),
            )
        };
        if value.is_null() {
            return Err(PropertiesError::NullPointer);
        }
        let cstr = unsafe { CStr::from_ptr(value) };
        return match cstr.to_str() {
            Ok(text) => Ok(text.to_owned()),
            Err(error) => Err(PropertiesError::StringError(error)),
        };
    }

    /// Gets a string property or returns None.
    pub fn get_string_opt(&self, name: &str) -> Result<Option<String>, PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let value = unsafe {
            crate::sdl3_properties::GetStringProperty(self.internal, c_name.as_ptr(), ptr::null())
        };
        if value.is_null() {
            return Ok(None);
        }
        let cstr = unsafe { CStr::from_ptr(value) };
        return match cstr.to_str() {
            Ok(text) => Ok(Some(text.to_owned())),
            Err(error) => Err(PropertiesError::StringError(error)),
        };
    }

    /// Copies all properties to another property set.
    #[doc(alias = "SDL_CopyProperties")]
    pub fn copy(&self, destination: &mut Properties) -> Result<(), PropertiesError> {
        let ok =
            unsafe { crate::sdl3_properties::CopyProperties(self.internal, destination.internal) };
        if !ok {
            return Err(PropertiesError::SdlError(get_error()));
        }
        return Ok(());
    }

    /// Clears a property.
    #[doc(alias = "SDL_ClearProperty")]
    pub fn clear(&mut self, name: &str) -> Result<(), PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let ok = unsafe { crate::sdl3_properties::ClearProperty(self.internal, c_name.as_ptr()) };
        if !ok {
            return Err(PropertiesError::SdlError(get_error()));
        }
        return Ok(());
    }

    /// Sets a boolean property.
    pub fn set_bool(&self, name: &str, value: bool) -> Result<(), PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let ok = unsafe {
            crate::sdl3_properties::SetBooleanProperty(self.internal, c_name.as_ptr(), value)
        };
        if !ok {
            return Err(PropertiesError::SdlError(get_error()));
        }
        return Ok(());
    }

    /// Sets a float property.
    pub fn set_float(&self, name: &str, value: f32) -> Result<(), PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let ok = unsafe {
            crate::sdl3_properties::SetFloatProperty(self.internal, c_name.as_ptr(), value)
        };
        if !ok {
            return Err(PropertiesError::SdlError(get_error()));
        }
        return Ok(());
    }

    /// Sets an integer property.
    pub fn set_number(&self, name: &str, value: i64) -> Result<(), PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let ok = unsafe {
            crate::sdl3_properties::SetNumberProperty(self.internal, c_name.as_ptr(), value)
        };
        if !ok {
            return Err(PropertiesError::SdlError(get_error()));
        }
        return Ok(());
    }

    /// Sets a string property.
    pub fn set_string(&self, name: &str, value: &str) -> Result<(), PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let c_value = match property_name(value) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let ok = unsafe {
            crate::sdl3_properties::SetStringProperty(
                self.internal,
                c_name.as_ptr(),
                c_value.as_ptr(),
            )
        };
        if !ok {
            return Err(PropertiesError::SdlError(get_error()));
        }
        return Ok(());
    }
}

impl Drop for Properties {
    fn drop(&mut self) {
        if !self.constant && self.internal.0 != 0 {
            unsafe {
                crate::sdl3_properties::DestroyProperties(self.internal);
            }
        }
        return;
    }
}

/// Property setter trait.
pub trait Setter<T> {
    fn set(&self, name: &str, value: T) -> Result<(), PropertiesError>;
}

impl Setter<bool> for Properties {
    #[doc(alias = "SDL_SetBooleanProperty")]
    fn set(&self, name: &str, value: bool) -> Result<(), PropertiesError> {
        return self.set_bool(name, value);
    }
}

impl Setter<f32> for Properties {
    #[doc(alias = "SDL_SetFloatProperty")]
    fn set(&self, name: &str, value: f32) -> Result<(), PropertiesError> {
        return self.set_float(name, value);
    }
}

impl Setter<i64> for Properties {
    #[doc(alias = "SDL_SetNumberProperty")]
    fn set(&self, name: &str, value: i64) -> Result<(), PropertiesError> {
        return self.set_number(name, value);
    }
}

impl Setter<&str> for Properties {
    #[doc(alias = "SDL_SetStringProperty")]
    fn set(&self, name: &str, value: &str) -> Result<(), PropertiesError> {
        return self.set_string(name, value);
    }
}

impl<T> Setter<*mut T> for Properties {
    #[doc(alias = "SDL_SetPointerProperty")]
    fn set(&self, name: &str, value: *mut T) -> Result<(), PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let ok = unsafe {
            crate::sdl3_properties::SetPointerProperty(
                self.internal,
                c_name.as_ptr(),
                value as *mut crate::c_void,
            )
        };
        if !ok {
            return Err(PropertiesError::SdlError(get_error()));
        }
        return Ok(());
    }
}

/// Property getter trait.
pub trait Getter<T> {
    fn get(&self, name: &str, default: T) -> Result<T, PropertiesError>;
}

impl Getter<bool> for Properties {
    #[doc(alias = "SDL_GetBooleanProperty")]
    fn get(&self, name: &str, default: bool) -> Result<bool, PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return Ok(unsafe {
            crate::sdl3_properties::GetBooleanProperty(self.internal, c_name.as_ptr(), default)
        });
    }
}

impl Getter<f32> for Properties {
    #[doc(alias = "SDL_GetFloatProperty")]
    fn get(&self, name: &str, default: f32) -> Result<f32, PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return Ok(unsafe {
            crate::sdl3_properties::GetFloatProperty(self.internal, c_name.as_ptr(), default)
        });
    }
}

impl Getter<i64> for Properties {
    #[doc(alias = "SDL_GetNumberProperty")]
    fn get(&self, name: &str, default: i64) -> Result<i64, PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return Ok(unsafe {
            crate::sdl3_properties::GetNumberProperty(self.internal, c_name.as_ptr(), default)
        });
    }
}

impl<T> Getter<*mut T> for Properties {
    #[doc(alias = "SDL_GetPointerProperty")]
    fn get(&self, name: &str, default: *mut T) -> Result<*mut T, PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let pointer = unsafe {
            crate::sdl3_properties::GetPointerProperty(
                self.internal,
                c_name.as_ptr(),
                default as *mut crate::c_void,
            )
        };
        if pointer.is_null() {
            return Err(PropertiesError::NullPointer);
        }
        return Ok(pointer as *mut T);
    }
}

/// Value types accepted by [`Properties::set`].
pub trait PropertySetValue {
    /// Sets this value on a property set.
    fn set_property(self, props: &Properties, name: &str) -> Result<(), PropertiesError>;
}

impl PropertySetValue for bool {
    fn set_property(self, props: &Properties, name: &str) -> Result<(), PropertiesError> {
        return props.set_bool(name, self);
    }
}

impl PropertySetValue for f32 {
    fn set_property(self, props: &Properties, name: &str) -> Result<(), PropertiesError> {
        return props.set_float(name, self);
    }
}

impl PropertySetValue for i64 {
    fn set_property(self, props: &Properties, name: &str) -> Result<(), PropertiesError> {
        return props.set_number(name, self);
    }
}

impl PropertySetValue for &str {
    fn set_property(self, props: &Properties, name: &str) -> Result<(), PropertiesError> {
        return props.set_string(name, self);
    }
}

impl PropertySetValue for String {
    fn set_property(self, props: &Properties, name: &str) -> Result<(), PropertiesError> {
        return props.set_string(name, &self);
    }
}

impl<T> PropertySetValue for *mut T {
    fn set_property(self, props: &Properties, name: &str) -> Result<(), PropertiesError> {
        let c_name = match property_name(name) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let ok = unsafe {
            crate::sdl3_properties::SetPointerProperty(
                props.internal,
                c_name.as_ptr(),
                self as *mut crate::c_void,
            )
        };
        if !ok {
            return Err(PropertiesError::SdlError(get_error()));
        }
        return Ok(());
    }
}

/// Value types accepted by [`Properties::get`].
pub trait PropertyGetValue: Sized {
    /// Gets a value from a property set, using `self` as the default.
    fn get_property(self, props: &Properties, name: &str) -> Result<Self, PropertiesError>;
}

impl PropertyGetValue for bool {
    fn get_property(self, props: &Properties, name: &str) -> Result<bool, PropertiesError> {
        return Getter::<bool>::get(props, name, self);
    }
}

impl PropertyGetValue for f32 {
    fn get_property(self, props: &Properties, name: &str) -> Result<f32, PropertiesError> {
        return Getter::<f32>::get(props, name, self);
    }
}

impl PropertyGetValue for i64 {
    fn get_property(self, props: &Properties, name: &str) -> Result<i64, PropertiesError> {
        return Getter::<i64>::get(props, name, self);
    }
}

impl<T> PropertyGetValue for *mut T {
    fn get_property(self, props: &Properties, name: &str) -> Result<*mut T, PropertiesError> {
        return Getter::<*mut T>::get(props, name, self);
    }
}

impl Properties {
    /// Sets a typed property value.
    pub fn set<T: PropertySetValue>(&self, name: &str, value: T) -> Result<(), PropertiesError> {
        return value.set_property(self, name);
    }

    /// Gets a typed property value, returning `default` when unset.
    pub fn get<T: PropertyGetValue>(&self, name: &str, default: T) -> Result<T, PropertiesError> {
        return default.get_property(self, name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn property_error_display() {
        let error = PropertiesError::NullPointer;
        assert_eq!(format!("{error}"), "Null pointer", "error display");
    }
}
