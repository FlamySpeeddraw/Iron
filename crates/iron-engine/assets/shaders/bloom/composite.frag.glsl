#version 330 core

in vec2 vTexCoord;

uniform sampler2D uInputTexture;
uniform sampler2D uBloomTexture;
uniform float uBloomIntensity = 0.15;

out vec4 FragColor;

void main()
{
    vec4 scene = texture(
        uInputTexture,
        vTexCoord
    );

    vec3 bloom = texture(
        uBloomTexture,
        vTexCoord
    ).rgb;

    vec3 color = scene.rgb
        + bloom * uBloomIntensity;

    FragColor = vec4(color, scene.a);
}