#version 330 core

in vec2 vTexCoord;

uniform sampler2D uInputTexture;

uniform float uExposure = 1.0;
uniform float uGamma = 2.2;
uniform int uToneMapping = 3;
uniform bool uGammaCorrection = true;

out vec4 FragColor;

vec3 reinhard(vec3 color)
{
    return color / (color + vec3(1.0));
}

vec3 exponential(vec3 color)
{
    return vec3(1.0) - exp(-color);
}

vec3 aces(vec3 color)
{
    const float a = 2.51;
    const float b = 0.03;
    const float c = 2.43;
    const float d = 0.59;
    const float e = 0.14;

    return clamp(
        (color * (a * color + b))
        / (color * (c * color + d) + e),
        0.0,
        1.0
    );
}

vec3 uncharted2Curve(vec3 color)
{
    const float A = 0.15;
    const float B = 0.50;
    const float C = 0.10;
    const float D = 0.20;
    const float E = 0.02;
    const float F = 0.30;

    return (
        (color * (A * color + C * B) + D * E)
        / (color * (A * color + B) + D * F)
    ) - E / F;
}

vec3 uncharted2(vec3 color)
{
    const float whitePoint = 11.2;
    const float exposureBias = 2.0;

    vec3 mapped = uncharted2Curve(
        color * exposureBias
    );

    vec3 whiteScale = vec3(1.0)
        / uncharted2Curve(vec3(whitePoint));

    return mapped * whiteScale;
}

vec3 applyToneMapping(vec3 color)
{
    switch (uToneMapping)
    {
        case 1:
            return reinhard(color);

        case 2:
            return exponential(color);

        case 3:
            return aces(color);

        case 4:
            return uncharted2(color);

        default:
            return color;
    }
}

void main()
{
    vec4 inputColor = texture(
        uInputTexture,
        vTexCoord
    );

    vec3 color = max(
        inputColor.rgb,
        vec3(0.0)
    );

    color *= uExposure;

    color = applyToneMapping(color);

    color = clamp(color, 0.0, 1.0);

    if (uGammaCorrection)
    {
        color = pow(
            color,
            vec3(1.0 / max(uGamma, 0.0001))
        );
    }

    FragColor = vec4(color, inputColor.a);
}