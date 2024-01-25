#version 330 core


in vec2 bLightPos;
in vec3 bLightColor;
out vec4 FragColor; 



void main()
{

    // Normalize Fragment Coord
    float x = gl_FragCoord.x / 1000.0 * 2 -1;
    float y = gl_FragCoord.y / 1000.0 * 2 -1;
    vec2 fragment_coordinates = vec2(x, y);

    // Make light position relative to screenspace
    

    FragColor = vec4(bLightColor, 1.0);

} 