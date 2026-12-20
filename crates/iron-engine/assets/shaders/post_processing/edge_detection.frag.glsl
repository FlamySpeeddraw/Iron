#version 330 core

in vec2 vTexCoord;

uniform sampler2D uInputTexture;
uniform float uStrength = 1.0;
uniform float uIntensity = 1.0;

out vec4 FragColor;

const float KERNEL_X[9] = float[](
    -1.0, 0.0, 1.0,
    -2.0, 0.0, 2.0,
    -1.0, 0.0, 1.0
);

const float KERNEL_Y[9] = float[](
    -1.0, -2.0, -1.0,
     0.0,  0.0,  0.0,
     1.0,  2.0,  1.0
);

float luminance(vec3 color)
{
    return dot(
        color,
        vec3(0.2126, 0.7152, 0.0722)
    );
}

void main()
{
    vec2 texelSize = 1.0 / vec2(
        textureSize(uInputTexture, 0)
    );

    float gradientX = 0.0;
    float gradientY = 0.0;

    int index = 0;

    for (int y = -1; y <= 1; ++y)
    {
        for (int x = -1; x <= 1; ++x)
        {
            vec2 offset = vec2(x, y) * texelSize;

            vec2 uv = clamp(
                vTexCoord + offset,
                vec2(0.0),
                vec2(1.0)
            );

            float value = luminance(
                texture(uInputTexture, uv).rgb
            );

            gradientX += value * KERNEL_X[index];
            gradientY += value * KERNEL_Y[index];

            ++index;
        }
    }

    float edge = clamp(
        length(vec2(gradientX, gradientY))
            * max(uStrength, 0.0),
        0.0,
        1.0
    );

    vec4 original = texture(
        uInputTexture,
        vTexCoord
    );

    vec3 result = mix(
        original.rgb,
        vec3(edge),
        clamp(uIntensity, 0.0, 1.0)
    );

    FragColor = vec4(result, original.a);
}