#version 330 core

uniform vec3 light_colors[100];
uniform vec2 light_positions[100];
uniform float light_radii[100];
uniform float light_brightnesses[100];
uniform int light_count;
uniform vec2 light_perspective;
uniform float wall_positions[2500];

out vec4 FragColor; 

vec2 coordinates;
vec4 final_color;


void main()
{


    final_color = vec4(0.0);

    // For each Light
    for (int i = 0; i < light_count; i++ ){

        vec3 light_color = normalize(light_colors[i]);
        vec2 light_position = light_positions[i] - light_perspective;
        float light_radius = light_radii[i];
        float light_brightness = light_brightnesses[i];


        // Calculate Distance
        float x = gl_FragCoord.x / 1000.0 * 2 -1;
        float y = gl_FragCoord.y / 1000.0 * 2 -1;
        coordinates = vec2(x, y);
        float light_dist = distance(light_position, coordinates);


        // If light close enought to illuminate pixel...
        if (light_dist <= light_radius) {

            float brightness = max(0.0, (light_radius - light_dist) / light_radius) * light_brightness;
            vec3 color = brightness * light_color;    
            final_color += vec4(color,0.0);


        }
    }


    FragColor = final_color;
} 