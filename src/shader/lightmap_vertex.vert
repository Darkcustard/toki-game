#version 330 core

layout (location = 0) in vec2 aPos;
layout (location = 1) in vec2 aLightPos;
layout (location = 2) in vec3 aLightColor;

uniform vec2 perspective;

out vec2 bLightPos;
out vec3 bLightColor;

void main()
{   
    bLightPos = aLightPos;
    bLightColor = aLightColor;
    gl_Position = vec4(aPos.x - perspective.x, aPos.y - perspective.y, 0.0, 1.0);
}