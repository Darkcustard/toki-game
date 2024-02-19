#version 330 core

layout (location = 0) in vec2 aPos;
layout (location = 1) in vec2 aLightPos;
layout (location = 2) in vec3 aLightColor;
layout (location = 3) in float aLightPenetration;

uniform vec2 perspective;
uniform vec2 window_resolution;

out vec2 bLightPos;
out vec3 bLightColor;
out vec2 bPlayerLocation;
out float bLightPenetration;

void main()
{   
    bLightPos = aLightPos;
    bLightColor = aLightColor;
    bPlayerLocation = perspective;
    bLightPenetration = aLightPenetration;

    float aspect_ratio = window_resolution.x / window_resolution.y;


    gl_Position = vec4((aPos.x - perspective.x) / aspect_ratio, aPos.y - perspective.y, 0.0, 1.0);
}