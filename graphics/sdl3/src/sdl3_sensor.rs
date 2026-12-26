use crate::*;

/// SDL struct `Sensor`.
#[repr(C)]
pub struct Sensor {
    _private: [u8; 0],
}

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct SensorID(pub u32);

/// SDL constant `STANDARD_GRAVITY`.
pub const STANDARD_GRAVITY: f32 = 9.80665;

/// SDL enum `SensorType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum SensorType {
    /// Returned for an invalid sensor
    INVALID = -1,
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// Unknown sensor type
    ACCEL = 1,
    /// Accelerometer
    GYRO = 2,
    /// Gyroscope
    ACCEL_L = 3,
    /// Accelerometer for left Joy-Con controller and Wii nunchuk
    GYRO_L = 4,
    /// Gyroscope for left Joy-Con controller
    ACCEL_R = 5,
    /// Accelerometer for right Joy-Con controller
    GYRO_R = 6,
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetSensors`.
    #[link_name = "SDL_GetSensors"]
    pub fn GetSensors(count: *mut c_int) -> *mut SensorID;
    /// SDL C binding `SDL_GetSensorNameForID`.
    #[link_name = "SDL_GetSensorNameForID"]
    pub fn GetSensorNameForID(instance_id: SensorID) -> *const c_char;
    /// SDL C binding `SDL_GetSensorTypeForID`.
    #[link_name = "SDL_GetSensorTypeForID"]
    pub fn GetSensorTypeForID(instance_id: SensorID) -> SensorType;
    /// SDL C binding `SDL_GetSensorNonPortableTypeForID`.
    #[link_name = "SDL_GetSensorNonPortableTypeForID"]
    pub fn GetSensorNonPortableTypeForID(instance_id: SensorID) -> c_int;
    /// SDL C binding `SDL_OpenSensor`.
    #[link_name = "SDL_OpenSensor"]
    pub fn OpenSensor(instance_id: SensorID) -> *mut Sensor;
    /// SDL C binding `SDL_GetSensorFromID`.
    #[link_name = "SDL_GetSensorFromID"]
    pub fn GetSensorFromID(instance_id: SensorID) -> *mut Sensor;
    /// SDL C binding `SDL_GetSensorProperties`.
    #[link_name = "SDL_GetSensorProperties"]
    pub fn GetSensorProperties(sensor: *mut Sensor) -> PropertiesID;
    /// SDL C binding `SDL_GetSensorName`.
    #[link_name = "SDL_GetSensorName"]
    pub fn GetSensorName(sensor: *mut Sensor) -> *const c_char;
    /// SDL C binding `SDL_GetSensorType`.
    #[link_name = "SDL_GetSensorType"]
    pub fn GetSensorType(sensor: *mut Sensor) -> SensorType;
    /// SDL C binding `SDL_GetSensorNonPortableType`.
    #[link_name = "SDL_GetSensorNonPortableType"]
    pub fn GetSensorNonPortableType(sensor: *mut Sensor) -> c_int;
    /// SDL C binding `SDL_GetSensorID`.
    #[link_name = "SDL_GetSensorID"]
    pub fn GetSensorID(sensor: *mut Sensor) -> SensorID;
    /// SDL C binding `SDL_GetSensorData`.
    #[link_name = "SDL_GetSensorData"]
    pub fn GetSensorData(sensor: *mut Sensor, data: *mut f32, num_values: c_int) -> bool;
    /// SDL C binding `SDL_CloseSensor`.
    #[link_name = "SDL_CloseSensor"]
    pub fn CloseSensor(sensor: *mut Sensor);
    /// SDL C binding `SDL_UpdateSensors`.
    #[link_name = "SDL_UpdateSensors"]
    pub fn UpdateSensors();
}
