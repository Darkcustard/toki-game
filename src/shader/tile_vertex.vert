#version 330 core

layout (location = 0) in vec3 aPos;
layout (location = 1) in vec2 aTexPos;

out vec2 bTexPos;
out float depth;
uniform vec2 perspective;
uniform vec2 window_resolution;


void main()
{
    bTexPos = aTexPos;
    depth = aPos.z;
    float aspect_ratio = window_resolution.x / window_resolution.y;

    gl_Position = vec4((aPos.x - perspective.x)/aspect_ratio, aPos.y - perspective.y, 0.0, 1.0);


}