#version 330 core

in vec2 vTexCoord;

uniform sampler2D uInputTexture;
uniform float uIntensity = 1.0;

out vec4 FragColor;

void main()
{
    vec4 color = texture(uInputTexture, vTexCoord);

    float luminance = dot(
        color.rgb,
        vec3(0.2126, 0.7152, 0.0722)
    );

    vec3 result = mix(
        color.rgb,
        vec3(luminance),
        clamp(uIntensity, 0.0, 1.0)
    );

    FragColor = vec4(result, color.a);
}