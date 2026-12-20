#version 330 core

const float PI = 3.14159265359;
const float EPSILON = 0.000001;
const float MIN_ROUGHNESS = 0.045;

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

struct PbrSurface
{
    vec3 albedo;
    vec3 normal;
    vec3 viewDirection;
    vec3 reflectance;
    vec3 emissive;
    float metallic;
    float roughness;
    float ambientOcclusion;
    float opacity;
};

in vec3 vWorldPosition;
in vec3 vNormal;
in vec2 vTexCoord;
in vec4 vLightSpacePosition;

uniform DirectionalLight uDirectionalLight;
uniform PointLight uPointLight;
uniform SpotLight uSpotLight;

uniform vec3 uAlbedoColor = vec3(1.0);
uniform float uMetallic = 0.0;
uniform float uRoughness = 0.5;
uniform float uAmbientOcclusion = 1.0;
uniform vec3 uEmissiveColor = vec3(0.0);
uniform float uEmissiveStrength = 0.0;
uniform float uOpacity = 1.0;

uniform vec2 uTiling = vec2(1.0);
uniform float uNormalStrength = 1.0;

uniform sampler2D uAlbedoMap;
uniform sampler2D uMetallicMap;
uniform sampler2D uRoughnessMap;
uniform sampler2D uNormalMap;
uniform sampler2D uAmbientOcclusionMap;
uniform sampler2D uEmissiveMap;

uniform bool uHasAlbedoMap = false;
uniform bool uHasMetallicMap = false;
uniform bool uHasRoughnessMap = false;
uniform bool uHasNormalMap = false;
uniform bool uHasAmbientOcclusionMap = false;
uniform bool uHasEmissiveMap = false;

uniform vec3 uAmbientColor;
uniform float uAmbientIntensity;

uniform sampler2D uShadowMap;
uniform bool uShadowsEnabled;
uniform float uShadowBias;
uniform float uShadowNormalBias;
uniform int uShadowPcfRadius;

uniform samplerCube uIrradianceMap;
uniform samplerCube uPrefilterMap;
uniform sampler2D uBrdfLut;

uniform bool uIblEnabled = false;
uniform float uIblIntensity = 1.0;
uniform float uMaxReflectionLod = 7.0;

uniform bool uHdrOutput = false;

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

    if (magnitude <= EPSILON)
    {
        return vec3(0.0);
    }

    return value / magnitude;
}

vec3 calculateNormal(vec2 uv)
{
    vec3 normal = safeNormalize(vNormal);

    if (!uHasNormalMap)
    {
        return normal;
    }

    vec3 positionDx = dFdx(vWorldPosition);
    vec3 positionDy = dFdy(vWorldPosition);

    vec2 uvDx = dFdx(uv);
    vec2 uvDy = dFdy(uv);

    float determinant =
        uvDx.x * uvDy.y - uvDx.y * uvDy.x;

    if (abs(determinant) <= 0.000000000001)
    {
        return normal;
    }

    vec3 tangent =
        (positionDx * uvDy.y - positionDy * uvDx.y)
        / determinant;

    vec3 bitangent =
        (positionDy * uvDx.x - positionDx * uvDy.x)
        / determinant;

    tangent = safeNormalize(
        tangent - normal * dot(normal, tangent)
    );

    if (dot(tangent, tangent) <= EPSILON)
    {
        return normal;
    }

    float handedness =
        dot(cross(normal, tangent), bitangent) < 0.0
        ? -1.0
        : 1.0;

    bitangent =
        safeNormalize(cross(normal, tangent))
        * handedness;

    mat3 tbn = mat3(
        tangent,
        bitangent,
        normal
    );

    vec3 mappedNormal =
        textureGrad(uNormalMap, uv, uvDx, uvDy).rgb
        * 2.0 - 1.0;

    mappedNormal.xy *= max(uNormalStrength, 0.0);

    mappedNormal = safeNormalize(mappedNormal);

    if (dot(mappedNormal, mappedNormal) <= EPSILON)
    {
        return normal;
    }

    return safeNormalize(tbn * mappedNormal);
}

float distributionGGX(
    vec3 normal,
    vec3 halfwayDirection,
    float roughness
)
{
    float alpha = roughness * roughness;
    float alphaSquared = alpha * alpha;

    float nDotH = clamp(
        dot(normal, halfwayDirection),
        0.0,
        1.0
    );

    float nDotHSquared = nDotH * nDotH;

    float denominator =
        nDotHSquared * (alphaSquared - 1.0) + 1.0;

    denominator = PI * denominator * denominator;

    return alphaSquared / max(
        denominator,
        0.000000000001
    );
}

float geometrySchlickGGX(
    float nDotDirection,
    float roughness
)
{
    float r = roughness + 1.0;
    float k = r * r / 8.0;

    float denominator =
        nDotDirection * (1.0 - k) + k;

    return nDotDirection / max(
        denominator,
        EPSILON
    );
}

float geometrySmith(
    vec3 normal,
    vec3 viewDirection,
    vec3 lightDirection,
    float roughness
)
{
    float nDotV = max(
        dot(normal, viewDirection),
        0.0
    );

    float nDotL = max(
        dot(normal, lightDirection),
        0.0
    );

    return geometrySchlickGGX(nDotV, roughness)
        * geometrySchlickGGX(nDotL, roughness);
}

vec3 fresnelSchlick(
    float cosine,
    vec3 reflectance
)
{
    float factor = pow(
        1.0 - clamp(cosine, 0.0, 1.0),
        5.0
    );

    return reflectance
        + (vec3(1.0) - reflectance) * factor;
}

vec3 fresnelSchlickRoughness(
    float cosine,
    vec3 reflectance,
    float roughness
)
{
    float factor = pow(
        1.0 - clamp(cosine, 0.0, 1.0),
        5.0
    );

    return reflectance
        + (
            max(vec3(1.0 - roughness), reflectance)
            - reflectance
        ) * factor;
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
        EPSILON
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
        vLightSpacePosition.xyz
        / vLightSpacePosition.w;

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

vec3 calculateBrdf(
    PbrSurface surface,
    vec3 lightDirection,
    vec3 radiance
)
{
    float nDotL = max(
        dot(surface.normal, lightDirection),
        0.0
    );

    float nDotV = max(
        dot(surface.normal, surface.viewDirection),
        0.0
    );

    if (nDotL <= 0.0 || nDotV <= 0.0)
    {
        return vec3(0.0);
    }

    vec3 halfwayDirection = safeNormalize(
        surface.viewDirection + lightDirection
    );

    float distribution = distributionGGX(
        surface.normal,
        halfwayDirection,
        surface.roughness
    );

    float geometry = geometrySmith(
        surface.normal,
        surface.viewDirection,
        lightDirection,
        surface.roughness
    );

    vec3 fresnel = fresnelSchlick(
        max(
            dot(halfwayDirection, surface.viewDirection),
            0.0
        ),
        surface.reflectance
    );

    vec3 specular =
        distribution * geometry * fresnel
        / max(4.0 * nDotV * nDotL, EPSILON);

    vec3 kD =
        (vec3(1.0) - fresnel)
        * (1.0 - surface.metallic);

    vec3 diffuse =
        kD * surface.albedo / PI;

    return (diffuse + specular)
        * radiance
        * nDotL;
}

vec3 calculateDirectionalLight(PbrSurface surface)
{
    if (uDirectionalLight.intensity <= 0.0)
    {
        return vec3(0.0);
    }

    vec3 lightDirection = safeNormalize(
        -uDirectionalLight.direction
    );

    vec3 radiance =
        uDirectionalLight.color
        * uDirectionalLight.intensity;

    float shadow = calculateShadow(
        safeNormalize(vNormal),
        lightDirection
    );

    return calculateBrdf(
        surface,
        lightDirection,
        radiance
    ) * (1.0 - shadow);
}

vec3 calculatePointLight(PbrSurface surface)
{
    if (uPointLight.intensity <= 0.0)
    {
        return vec3(0.0);
    }

    vec3 offset =
        uPointLight.position - vWorldPosition;

    float distanceToLight = length(offset);

    vec3 lightDirection = safeNormalize(offset);

    float attenuation = calculateAttenuation(
        distanceToLight,
        uPointLight.constant,
        uPointLight.linear,
        uPointLight.quadratic
    );

    vec3 radiance =
        uPointLight.color
        * uPointLight.intensity
        * attenuation;

    return calculateBrdf(
        surface,
        lightDirection,
        radiance
    );
}

vec3 calculateSpotLight(PbrSurface surface)
{
    if (uSpotLight.intensity <= 0.0)
    {
        return vec3(0.0);
    }

    vec3 offset =
        uSpotLight.position - vWorldPosition;

    float distanceToLight = length(offset);

    vec3 lightDirection = safeNormalize(offset);

    float theta = dot(
        lightDirection,
        safeNormalize(-uSpotLight.direction)
    );

    float epsilon = max(
        uSpotLight.innerCutoff
        - uSpotLight.outerCutoff,
        EPSILON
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

    vec3 radiance =
        uSpotLight.color
        * uSpotLight.intensity
        * attenuation
        * coneIntensity;

    return calculateBrdf(
        surface,
        lightDirection,
        radiance
    );
}

vec3 calculateAmbient(PbrSurface surface)
{
    float nDotV = clamp(
        dot(surface.normal, surface.viewDirection),
        0.0,
        1.0
    );

    vec3 fresnel = fresnelSchlick(
        nDotV,
        surface.reflectance
    );

    vec3 kD =
        (vec3(1.0) - fresnel)
        * (1.0 - surface.metallic);

    return kD
        * surface.albedo
        * uAmbientColor
        * uAmbientIntensity
        * surface.ambientOcclusion;
}

vec3 calculateIBL(PbrSurface surface)
{
    float nDotV = clamp(
        dot(surface.normal, surface.viewDirection),
        0.0,
        1.0
    );

    vec3 reflection = reflect(
        -surface.viewDirection,
        surface.normal
    );

    vec3 fresnel = fresnelSchlickRoughness(
        nDotV,
        surface.reflectance,
        surface.roughness
    );

    vec3 kD =
        (vec3(1.0) - fresnel)
        * (1.0 - surface.metallic);

    vec3 irradiance = texture(
        uIrradianceMap,
        surface.normal
    ).rgb;

    vec3 diffuse =
        irradiance * surface.albedo;

    float lod =
        surface.roughness * uMaxReflectionLod;

    vec3 prefiltered = textureLod(
        uPrefilterMap,
        reflection,
        lod
    ).rgb;

    vec2 brdf = texture(
        uBrdfLut,
        vec2(nDotV, surface.roughness)
    ).rg;

    vec3 specular =
        prefiltered
        * (surface.reflectance * brdf.x + brdf.y);

    return (kD * diffuse + specular)
        * surface.ambientOcclusion
        * uIblIntensity;
}

PbrSurface createSurface()
{
    PbrSurface surface;

    vec2 uv = vTexCoord * uTiling;

    vec4 albedo = vec4(
        uAlbedoColor,
        uOpacity
    );

    if (uHasAlbedoMap)
    {
        albedo *= texture(uAlbedoMap, uv);
    }

    float metallic = uMetallic;

    if (uHasMetallicMap)
    {
        metallic *= texture(uMetallicMap, uv).r;
    }

    float roughness = uRoughness;

    if (uHasRoughnessMap)
    {
        roughness *= texture(uRoughnessMap, uv).r;
    }

    float ambientOcclusion = uAmbientOcclusion;

    if (uHasAmbientOcclusionMap)
    {
        ambientOcclusion *=
            texture(uAmbientOcclusionMap, uv).r;
    }

    vec3 emissive = uEmissiveColor;

    if (uHasEmissiveMap)
    {
        emissive *= texture(uEmissiveMap, uv).rgb;
    }

    surface.albedo = clamp(
        albedo.rgb,
        vec3(0.0),
        vec3(1.0)
    );

    surface.opacity = clamp(
        albedo.a,
        0.0,
        1.0
    );

    surface.normal = calculateNormal(uv);

    surface.viewDirection = safeNormalize(
        uCameraPosition.xyz - vWorldPosition
    );

    surface.metallic = clamp(
        metallic,
        0.0,
        1.0
    );

    surface.roughness = clamp(
        roughness,
        MIN_ROUGHNESS,
        1.0
    );

    surface.ambientOcclusion = clamp(
        ambientOcclusion,
        0.0,
        1.0
    );

    surface.emissive =
        max(emissive, vec3(0.0))
        * max(uEmissiveStrength, 0.0);

    surface.reflectance = mix(
        vec3(0.04),
        surface.albedo,
        surface.metallic
    );

    return surface;
}

vec3 toneMapping(vec3 color)
{
    return color / (color + vec3(1.0));
}

vec3 gammaCorrection(vec3 color)
{
    return pow(
        max(color, vec3(0.0)),
        vec3(1.0 / 2.2)
    );
}

void main()
{
    PbrSurface surface = createSurface();

    vec3 color = uIblEnabled
        ? calculateIBL(surface)
        : calculateAmbient(surface);

    color += calculateDirectionalLight(surface);
    color += calculatePointLight(surface);
    color += calculateSpotLight(surface);
    color += surface.emissive;

    color = max(color, vec3(0.0));

    if (!uHdrOutput)
    {
        color = toneMapping(color);
        color = gammaCorrection(color);
    }

    FragColor = vec4(color, surface.opacity);
}