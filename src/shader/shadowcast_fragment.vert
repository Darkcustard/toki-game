#version 330 core


in vec2 bLightPos;
in vec3 bLightColor;
in vec2 bPlayerLocation;
in float bLightPenetration;

out vec4 FragColor; 

uniform vec2 window_resolution;

void main()
{

    float aspect_ratio = window_resolution.x / window_resolution.y;

    
    // Normalize Fragment Coord
    float x = (gl_FragCoord.x / window_resolution.x * 2 -1) * aspect_ratio;
    float y = gl_FragCoord.y / window_resolution.y * 2 -1;
    vec2 fragment_coordinates = vec2(x, y);

    // Make light position relative to screenspace
    vec2 light_local_pos = bLightPos-bPlayerLocation;
    float fragment_distance = max(0.0,distance(fragment_coordinates, light_local_pos));


    vec3 final_light_value = min(bLightColor, bLightColor * bLightPenetration / pow(fragment_distance*2.0, 2) ) ;
    

    FragColor = vec4(final_light_value, 1.0);

} 