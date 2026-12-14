use glow::HasContext;

pub(crate) struct DebugOutput {
    enabled: bool,
    callback_available: bool,
}

impl DebugOutput {
    pub(crate) fn new(gl: &mut glow::Context, enabled: bool) -> Self {
        let mut debug = Self {
            enabled,
            callback_available: false,
        };

        if !enabled {
            return debug;
        }

        unsafe {
            let major = gl.get_parameter_i32(glow::MAJOR_VERSION);
            let minor = gl.get_parameter_i32(glow::MINOR_VERSION);

            let core_support = major > 4 || (major == 4 && minor >= 3);
            let extension_support = gl.supported_extensions().contains("GL_KHR_debug");

            println!(
                "[OpenGL] Version: {}",
                gl.get_parameter_string(glow::VERSION)
            );
            println!(
                "[OpenGL] Renderer: {}",
                gl.get_parameter_string(glow::RENDERER)
            );
            println!("[OpenGL] Vendor: {}", gl.get_parameter_string(glow::VENDOR));

            if core_support || extension_support {
                gl.enable(glow::DEBUG_OUTPUT);
                gl.enable(glow::DEBUG_OUTPUT_SYNCHRONOUS);
                gl.debug_message_callback(|source, message_type, id, severity, message| {
                    if severity == glow::DEBUG_SEVERITY_NOTIFICATION {
                        return;
                    }

                    eprintln!(
                        "[OpenGL][{}][{}][{}][{}] {}",
                        Self::severity_name(severity),
                        Self::source_name(source),
                        Self::type_name(message_type),
                        id,
                        message
                    );
                });

                debug.callback_available = true;

                println!("[OpenGL] Debug callback enabled");
            } else {
                println!("[OpenGL] Debug callback unavailable, using glGetError");
            }
        }

        debug
    }

    pub(crate) fn check_errors(&self, gl: &glow::Context, operation: &str) {
        if !self.enabled || self.callback_available {
            return;
        }

        unsafe {
            for _ in 0..32 {
                let error = gl.get_error();

                if error == glow::NO_ERROR {
                    break;
                }

                eprintln!("[OpenGL][ERROR][{}] 0x{:04X}", operation, error);
            }
        }
    }

    pub(crate) fn shutdown(&self, gl: &glow::Context) {
        if self.callback_available {
            unsafe {
                gl.disable(glow::DEBUG_OUTPUT_SYNCHRONOUS);
                gl.disable(glow::DEBUG_OUTPUT);
            }
        }
    }

    fn severity_name(value: u32) -> &'static str {
        match value {
            glow::DEBUG_SEVERITY_HIGH => "HIGH",
            glow::DEBUG_SEVERITY_MEDIUM => "MEDIUM",
            glow::DEBUG_SEVERITY_LOW => "LOW",
            glow::DEBUG_SEVERITY_NOTIFICATION => "INFO",
            _ => "UNKNOWN",
        }
    }

    fn source_name(value: u32) -> &'static str {
        match value {
            glow::DEBUG_SOURCE_API => "API",
            glow::DEBUG_SOURCE_WINDOW_SYSTEM => "WINDOW",
            glow::DEBUG_SOURCE_SHADER_COMPILER => "SHADER",
            glow::DEBUG_SOURCE_THIRD_PARTY => "THIRD_PARTY",
            glow::DEBUG_SOURCE_APPLICATION => "APPLICATION",
            glow::DEBUG_SOURCE_OTHER => "OTHER",
            _ => "UNKNOWN",
        }
    }

    fn type_name(value: u32) -> &'static str {
        match value {
            glow::DEBUG_TYPE_ERROR => "ERROR",
            glow::DEBUG_TYPE_DEPRECATED_BEHAVIOR => "DEPRECATED",
            glow::DEBUG_TYPE_UNDEFINED_BEHAVIOR => "UNDEFINED",
            glow::DEBUG_TYPE_PORTABILITY => "PORTABILITY",
            glow::DEBUG_TYPE_PERFORMANCE => "PERFORMANCE",
            glow::DEBUG_TYPE_OTHER => "OTHER",
            _ => "UNKNOWN",
        }
    }
}
