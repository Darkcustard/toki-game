#version 330 core

uniform sampler2D tile_texture;

in vec2 bTexPos;
out vec4 FragColor;

void main()
{

    FragColor = texture(tile_texture, bTexPos);

}