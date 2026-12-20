#version 330 core

in vec2 vTexCoord;

uniform sampler2D uInputTexture;
uniform float uThreshold = 1.0;
uniform float uSoftKnee = 0.5;
uniform float uDownsampleFactor = 2.0;

out vec4 FragColor;

vec3 extractBrightness(vec3 color)
{
    color = max(color, vec3(0.0));

    float brightness = max(
        color.r,
        max(color.g, color.b)
    );

    float knee = max(
        uThreshold * uSoftKnee,
        0.00001
    );

    float soft = brightness - uThreshold + knee;

    soft = clamp(soft, 0.0, 2.0 * knee);

    soft = soft * soft / (4.0 * knee);

    float contribution = max(
        brightness - uThreshold,
        soft
    );

    contribution /= max(brightness, 0.00001);

    return color * contribution;
}

void main()
{
    vec2 texelSize = 1.0 / vec2(
        textureSize(uInputTexture, 0)
    );

    vec2 offset = texelSize
        * max(uDownsampleFactor - 1.0, 0.0)
        * 0.5;

    vec3 color = vec3(0.0);

    color += extractBrightness(texture(
        uInputTexture,
        vTexCoord + vec2(-offset.x, -offset.y)
    ).rgb);

    color += extractBrightness(texture(
        uInputTexture,
        vTexCoord + vec2(offset.x, -offset.y)
    ).rgb);

    color += extractBrightness(texture(
        uInputTexture,
        vTexCoord + vec2(-offset.x, offset.y)
    ).rgb);

    color += extractBrightness(texture(
        uInputTexture,
        vTexCoord + vec2(offset.x, offset.y)
    ).rgb);

    FragColor = vec4(color * 0.25, 1.0);
}