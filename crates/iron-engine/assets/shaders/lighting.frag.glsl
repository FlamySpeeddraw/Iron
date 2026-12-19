#version 330 core

struct DirectionalLight
{
    vec3 direction;
    vec3 color;
    float intensity;
};

struct PointLight
{
    vec3 position;
    vec3 color;
    float intensity;
    float constant;
    float linear;
    float quadratic;
};

struct SpotLight
{
    vec3 position;
    vec3 direction;
    vec3 color;
    float intensity;
    float innerCutoff;
    float outerCutoff;
    float constant;
    float linear;
    float quadratic;
};

in vec3 vWorldPosition;
in vec3 vNormal;
in vec2 vTexCoord;
in vec4 vLightSpacePosition;

uniform DirectionalLight uDirectionalLight;
uniform PointLight uPointLight;
uniform SpotLight uSpotLight;

uniform sampler2D uAlbedo;
uniform vec4 uTint;
uniform vec2 uTiling;
uniform vec3 uSpecularColor;
uniform float uShininess;

uniform vec3 uAmbientColor;
uniform float uAmbientIntensity;

uniform sampler2D uShadowMap;
uniform bool uShadowsEnabled;
uniform float uShadowBias;
uniform float uShadowNormalBias;
uniform int uShadowPcfRadius;

layout(std140) uniform CameraData
{
    mat4 uView;
    mat4 uProjection;
    mat4 uViewProjection;
    vec4 uCameraPosition;
};

out vec4 FragColor;

vec3 safeNormalize(vec3 value)
{
    float magnitude = length(value);

    if (magnitude <= 0.000001)
    {
        return vec3(0.0);
    }

    return value / magnitude;
}

float calculateAttenuation(
    float distanceToLight,
    float constant,
    float linear,
    float quadratic
)
{
    return 1.0 / max(
        constant
        + linear * distanceToLight
        + quadratic * distanceToLight * distanceToLight,
        0.000001
    );
}

float calculateShadow(
    vec3 normal,
    vec3 lightDirection
)
{
    if (!uShadowsEnabled)
    {
        return 0.0;
    }

    if (vLightSpacePosition.w <= 0.0)
    {
        return 0.0;
    }

    vec3 projected =
        vLightSpacePosition.xyz / vLightSpacePosition.w;

    projected = projected * 0.5 + 0.5;

    if (any(lessThan(projected, vec3(0.0))) ||
        any(greaterThan(projected, vec3(1.0))))
    {
        return 0.0;
    }

    float alignment = clamp(
        dot(normal, lightDirection),
        0.0,
        1.0
    );

    float bias = max(
        uShadowBias,
        uShadowNormalBias * (1.0 - alignment)
    );

    vec2 texelSize =
        1.0 / vec2(textureSize(uShadowMap, 0));

    int radius = clamp(uShadowPcfRadius, 0, 4);

    float shadow = 0.0;
    float samples = 0.0;

    for (int x = -radius; x <= radius; ++x)
    {
        for (int y = -radius; y <= radius; ++y)
        {
            vec2 uv =
                projected.xy + vec2(x, y) * texelSize;

            if (all(greaterThanEqual(uv, vec2(0.0))) &&
                all(lessThanEqual(uv, vec2(1.0))))
            {
                float closestDepth =
                    texture(uShadowMap, uv).r;

                shadow +=
                    projected.z - bias > closestDepth
                    ? 1.0
                    : 0.0;
            }

            samples += 1.0;
        }
    }

    return shadow / samples;
}

vec3 calculateLighting(
    vec3 normal,
    vec3 lightDirection,
    vec3 viewDirection,
    vec3 albedo,
    vec3 lightColor,
    float intensity
)
{
    float diffuseFactor = max(
        dot(normal, lightDirection),
        0.0
    );

    vec3 diffuse = albedo * diffuseFactor;

    float specularFactor = 0.0;

    if (diffuseFactor > 0.0)
    {
        vec3 halfwayDirection = safeNormalize(
            lightDirection + viewDirection
        );

        specularFactor = pow(
            max(dot(normal, halfwayDirection), 0.0),
            max(uShininess, 1.0)
        );
    }

    vec3 specular = uSpecularColor * specularFactor;

    return (diffuse + specular) * lightColor * intensity;
}

vec3 calculateDirectionalLight(
    vec3 normal,
    vec3 viewDirection,
    vec3 albedo
)
{
    if (uDirectionalLight.intensity <= 0.0)
    {
        return vec3(0.0);
    }

    vec3 lightDirection = safeNormalize(
        -uDirectionalLight.direction
    );

    float shadow = calculateShadow(
        normal,
        lightDirection
    );

    return calculateLighting(
        normal,
        lightDirection,
        viewDirection,
        albedo,
        uDirectionalLight.color,
        uDirectionalLight.intensity
    ) * (1.0 - shadow);
}

vec3 calculatePointLight(
    vec3 normal,
    vec3 viewDirection,
    vec3 albedo
)
{
    vec3 offset = uPointLight.position - vWorldPosition;

    float distanceToLight = length(offset);

    vec3 lightDirection = safeNormalize(offset);

    float attenuation = calculateAttenuation(
        distanceToLight,
        uPointLight.constant,
        uPointLight.linear,
        uPointLight.quadratic
    );

    return calculateLighting(
        normal,
        lightDirection,
        viewDirection,
        albedo,
        uPointLight.color,
        uPointLight.intensity
    ) * attenuation;
}

vec3 calculateSpotLight(
    vec3 normal,
    vec3 viewDirection,
    vec3 albedo
)
{
    vec3 offset = uSpotLight.position - vWorldPosition;

    float distanceToLight = length(offset);

    vec3 lightDirection = safeNormalize(offset);

    float theta = dot(
        lightDirection,
        safeNormalize(-uSpotLight.direction)
    );

    float epsilon = max(
        uSpotLight.innerCutoff - uSpotLight.outerCutoff,
        0.000001
    );

    float coneIntensity = clamp(
        (theta - uSpotLight.outerCutoff) / epsilon,
        0.0,
        1.0
    );

    float attenuation = calculateAttenuation(
        distanceToLight,
        uSpotLight.constant,
        uSpotLight.linear,
        uSpotLight.quadratic
    );

    return calculateLighting(
        normal,
        lightDirection,
        viewDirection,
        albedo,
        uSpotLight.color,
        uSpotLight.intensity
    ) * attenuation * coneIntensity;
}

void main()
{
    vec4 albedo = texture(
        uAlbedo,
        vTexCoord * uTiling
    ) * uTint;

    vec3 normal = safeNormalize(vNormal);

    vec3 viewDirection = safeNormalize(
        uCameraPosition.xyz - vWorldPosition
    );

    vec3 ambient =
        albedo.rgb * uAmbientColor * uAmbientIntensity;

    vec3 result = ambient;

    result += calculateDirectionalLight(
        normal,
        viewDirection,
        albedo.rgb
    );

    result += calculatePointLight(
        normal,
        viewDirection,
        albedo.rgb
    );

    result += calculateSpotLight(
        normal,
        viewDirection,
        albedo.rgb
    );

    FragColor = vec4(result, albedo.a);
}