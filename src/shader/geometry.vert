#version 330 core

//uniforms
layout (points) in;
layout (triangle_strip, max_vertices = 4) out;

in vec2 bTexSize;
in vec4 bColor;

out vec2 cTexSize;
out vec4 cColor;

vec4 origin;
float side;

void main() { 

      
origin = vec4(gl_Position.x, gl_Position.y, gl_Position.z, 0);
side = 0.1;

cTexSize = bTexSize;
cColor = bColor;

origin + vec4(0.0, 0.0, 0.0, 0.0);
EmitVertex();

origin + vec4(side, 0.0, 0.0, 0.0);
EmitVertex();

origin + vec4(side, side, 0.0, 0.0);
EmitVertex();

origin + vec4(0.0, side, 0.0, 0.0);
EmitVertex();

EndPrimitive();
    


} 