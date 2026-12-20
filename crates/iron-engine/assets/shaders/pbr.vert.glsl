#version 330 core

layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec2 aTexCoord;

layout(location = 4) in mat4 aInstanceModel;

uniform bool uInstanced = false;

uniform mat4 uModel;
uniform mat3 uNormalMatrix;
uniform mat4 uLightSpaceMatrix;

layout(std140) uniform CameraData
{
    mat4 uView;
    mat4 uProjection;
    mat4 uViewProjection;
    vec4 uCameraPosition;
};

out vec3 vWorldPosition;
out vec3 vNormal;
out vec2 vTexCoord;
out vec4 vLightSpacePosition;

void main() {
    mat4 model = uModel;
    mat3 normalMatrix = uNormalMatrix;

    if (uInstanced) {
        model = aInstanceModel;
        normalMatrix = transpose(inverse(mat3(model)));
    }

    vec4 worldPosition = model * vec4(aPosition, 1.0);

    vWorldPosition = worldPosition.xyz;
    vNormal = normalMatrix * aNormal;
    vTexCoord = aTexCoord;

    vLightSpacePosition =
        uLightSpaceMatrix * worldPosition;

    gl_Position = uViewProjection * worldPosition;
}