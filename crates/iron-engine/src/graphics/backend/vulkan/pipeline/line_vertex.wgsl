struct Output {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
}

@vertex
fn main(@location(0) clip: vec4<f32>, @location(1) color: vec3<f32>) -> Output {
    return Output(vec4<f32>(clip.xy, 0.5 * (clip.z + clip.w), clip.w), color);
}
