use super::GraphicsApi;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum WindowSystem {
    Win32,
    X11,
    Wayland,
    Cocoa,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlatformSupport {
    pub compiled: bool,
    pub window_systems: &'static [WindowSystem],
    pub experimental: bool,
}

impl GraphicsApi {
    pub const fn platform_support(self) -> PlatformSupport {
        match self {
            Self::Vulkan => PlatformSupport {
                compiled: cfg!(feature = "vulkan"),
                window_systems: if cfg!(windows) {
                    &[WindowSystem::Win32]
                } else if cfg!(target_os = "linux") {
                    &[WindowSystem::X11, WindowSystem::Wayland]
                } else if cfg!(target_os = "macos") {
                    &[WindowSystem::Cocoa]
                } else {
                    &[]
                },
                experimental: cfg!(target_os = "macos"),
            },
        }
    }
}

#[cfg(feature = "vulkan")]
impl TryFrom<glfw::Platform> for WindowSystem {
    type Error = super::BackendError;
    fn try_from(platform: glfw::Platform) -> Result<Self, Self::Error> {
        match platform {
            glfw::Platform::Win32 => Ok(Self::Win32),
            glfw::Platform::X11 => Ok(Self::X11),
            glfw::Platform::Wayland => Ok(Self::Wayland),
            glfw::Platform::MacOS => Ok(Self::Cocoa),
            _ => Err(super::BackendError(format!(
                "Unsupported GLFW platform: {platform:?}"
            ))),
        }
    }
}

#[cfg(all(test, feature = "vulkan"))]
mod tests {
    use super::*;
    #[test]
    fn desktop_surfaces_require_a_real_window_system() {
        for (platform, system) in [
            (glfw::Platform::X11, WindowSystem::X11),
            (glfw::Platform::Wayland, WindowSystem::Wayland),
            (glfw::Platform::Win32, WindowSystem::Win32),
            (glfw::Platform::MacOS, WindowSystem::Cocoa),
        ] {
            assert_eq!(WindowSystem::try_from(platform).unwrap(), system);
        }
        assert!(WindowSystem::try_from(glfw::Platform::Null).is_err());
        assert!(WindowSystem::try_from(glfw::Platform::Any).is_err());
    }
}
