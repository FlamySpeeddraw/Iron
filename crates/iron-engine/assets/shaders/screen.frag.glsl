#version 330 core

in vec2 vTexCoord;

out vec4 FragColor;

uniform sampler2D uScreenTexture;
uniform int uEffect;

void main() {
    vec4 color = texture(uScreenTexture, vTexCoord);

    if (uEffect == 1) {
        float gray = dot(color.rgb, vec3(0.2126, 0.7152, 0.0722));

        color.rgb = vec3(gray);
    } else if (uEffect == 2) {
        color.rgb = vec3(1.0) - color.rgb;
    } else if (uEffect == 3) {
        color.rgb *= vec3(0.65, 1.0, 0.65);
    }

    FragColor = color;
}