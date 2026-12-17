use crate::{DirectionalLight, EngineError, EngineResult, PointLight, ShaderId, SpotLight};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn set_uniform_directional_light(
        &mut self,
        shader: ShaderId,
        name: &str,
        light: &DirectionalLight,
    ) -> EngineResult<()> {
        if !light.is_valid() {
            return Err(EngineError::InvalidLightConfiguration);
        }

        let direction = light
            .normalized_direction()
            .ok_or(EngineError::InvalidLightConfiguration)?;

        self.set_uniform_vec3(shader, &format!("{name}.direction"), direction.to_array())?;

        self.set_uniform_vec3(shader, &format!("{name}.color"), light.color.to_array())?;

        self.set_uniform_float(shader, &format!("{name}.intensity"), light.intensity)?;

        Ok(())
    }

    pub fn set_uniform_point_light(
        &mut self,
        shader: ShaderId,
        name: &str,
        light: &PointLight,
    ) -> EngineResult<()> {
        if !light.is_valid() {
            return Err(EngineError::InvalidLightConfiguration);
        }

        self.set_uniform_vec3(
            shader,
            &format!("{name}.position"),
            light.position.to_array(),
        )?;

        self.set_uniform_vec3(shader, &format!("{name}.color"), light.color.to_array())?;

        self.set_uniform_float(shader, &format!("{name}.intensity"), light.intensity)?;

        self.set_uniform_float(
            shader,
            &format!("{name}.constant"),
            light.attenuation.constant,
        )?;

        self.set_uniform_float(shader, &format!("{name}.linear"), light.attenuation.linear)?;

        self.set_uniform_float(
            shader,
            &format!("{name}.quadratic"),
            light.attenuation.quadratic,
        )?;

        Ok(())
    }

    pub fn set_uniform_spot_light(
        &mut self,
        shader: ShaderId,
        name: &str,
        light: &SpotLight,
    ) -> EngineResult<()> {
        if !light.is_valid() {
            return Err(EngineError::InvalidLightConfiguration);
        }

        let direction = light
            .normalized_direction()
            .ok_or(EngineError::InvalidLightConfiguration)?;

        self.set_uniform_vec3(
            shader,
            &format!("{name}.position"),
            light.position.to_array(),
        )?;

        self.set_uniform_vec3(shader, &format!("{name}.direction"), direction.to_array())?;

        self.set_uniform_vec3(shader, &format!("{name}.color"), light.color.to_array())?;

        self.set_uniform_float(shader, &format!("{name}.intensity"), light.intensity)?;

        self.set_uniform_float(shader, &format!("{name}.innerCutoff"), light.inner_cutoff())?;

        self.set_uniform_float(shader, &format!("{name}.outerCutoff"), light.outer_cutoff())?;

        self.set_uniform_float(
            shader,
            &format!("{name}.constant"),
            light.attenuation.constant,
        )?;

        self.set_uniform_float(shader, &format!("{name}.linear"), light.attenuation.linear)?;

        self.set_uniform_float(
            shader,
            &format!("{name}.quadratic"),
            light.attenuation.quadratic,
        )?;

        Ok(())
    }
}
