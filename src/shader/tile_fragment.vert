#version 330 core

uniform sampler2D tile_texture;
uniform sampler2D light_texture;

in vec2 bTexPos;
in vec4 bColor;
out vec4 FragColor;

void main()
{
    float xPix = gl_FragCoord.x / 1000.0;
    float yPix = gl_FragCoord.y / 1000.0;

    FragColor = texture(tile_texture, bTexPos) * texture(light_texture, vec2(xPix, yPix));

}