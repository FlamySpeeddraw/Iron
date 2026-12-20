#version 330 core

in vec2 vTexCoord;

uniform sampler2D uInputTexture;
uniform bool uHorizontal = true;
uniform float uRadius = 1.0;

out vec4 FragColor;

const float WEIGHTS[5] = float[](
    0.2270270270,
    0.1945945946,
    0.1216216216,
    0.0540540541,
    0.0162162162
);

void main()
{
    vec2 texelSize = 1.0 / vec2(
        textureSize(uInputTexture, 0)
    );

    vec2 direction = uHorizontal
        ? vec2(texelSize.x, 0.0)
        : vec2(0.0, texelSize.y);

    direction *= uRadius;

    vec3 result = texture(
        uInputTexture,
        vTexCoord
    ).rgb * WEIGHTS[0];

    for (int i = 1; i < 5; ++i)
    {
        vec2 offset = direction * float(i);

        result += texture(
            uInputTexture,
            vTexCoord + offset
        ).rgb * WEIGHTS[i];

        result += texture(
            uInputTexture,
            vTexCoord - offset
        ).rgb * WEIGHTS[i];
    }

    FragColor = vec4(result, 1.0);
}