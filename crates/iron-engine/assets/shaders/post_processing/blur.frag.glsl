#version 330 core

in vec2 vTexCoord;

uniform sampler2D uInputTexture;
uniform float uRadius = 2.0;
uniform float uIntensity = 1.0;

out vec4 FragColor;

const float WEIGHTS[5] = float[](
    1.0,
    4.0,
    6.0,
    4.0,
    1.0
);

void main()
{
    vec2 texelSize = 1.0 / vec2(
        textureSize(uInputTexture, 0)
    );

    vec4 original = texture(
        uInputTexture,
        vTexCoord
    );

    vec3 blurred = vec3(0.0);

    float radius = max(uRadius, 0.0);

    for (int y = -2; y <= 2; ++y)
    {
        for (int x = -2; x <= 2; ++x)
        {
            vec2 offset = vec2(x, y)
                * texelSize
                * radius;

            float weight =
                WEIGHTS[x + 2] * WEIGHTS[y + 2];

            vec2 uv = clamp(
                vTexCoord + offset,
                vec2(0.0),
                vec2(1.0)
            );

            blurred += texture(
                uInputTexture,
                uv
            ).rgb * weight;
        }
    }

    blurred /= 256.0;

    vec3 result = mix(
        original.rgb,
        blurred,
        clamp(uIntensity, 0.0, 1.0)
    );

    FragColor = vec4(result, original.a);
}