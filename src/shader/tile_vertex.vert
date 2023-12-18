#version 330 core

layout (location = 0) in vec3 aPos;
layout (location = 1) in vec2 aTexPos;

out vec2 bTexPos;
uniform vec2 perspective;


void main()
{
    bTexPos = aTexPos;
    gl_Position = vec4(aPos.x - perspective.x, aPos.y - perspective.y, aPos.z, 1.0);


}