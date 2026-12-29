#version unified 330 core, 300 es
#ifdef GLSL_ES
precision highp float;
precision highp sampler2D;
#endif
VARYING vec4 color;
VARYING vec2 uv;
flat VARYING vec2 frameX;
#ifdef VERTEX_SHADER
in vec2 a_pos;
in vec2 a_uv;
in vec2 a_frame_x;
in vec4 a_color;
uniform vec2 u_size;
void main(){
	uv=a_uv;
	frameX=a_frame_x;
	color=vec4(pow(a_color.rgb, vec3(2.2)), a_color.a);
	gl_Position=vec4((a_pos/u_size*2.-1.)*vec2(1.,-1.),0.,1.);
}
#endif
#ifdef FRAGMENT_SHADER
#include "pixelart.glsl"
uniform sampler2D u_atlas;
out vec4 frag;
void main(){
	frag=color;
	if(uv.x>=0.){
		vec4 texel=sampleSprite(u_atlas,uv,frameX);
		// A zero tint alpha draws the sprite mask in a flat color.
		frag=vec4(color.a==0. ? color.rgb : pow(texel.rgb,vec3(2.2)),texel.a);
	}
}
#endif
