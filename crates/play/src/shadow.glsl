#version unified 330 core, 300 es
#ifdef GLSL_ES
precision highp float;
#endif
#ifdef VERTEX_SHADER
in vec3 a_pos;
#ifdef PREPASS
invariant gl_Position;
uniform mat4 u_transform;
#else
uniform vec2 u_shadow_center;
uniform vec2 u_sun_slope;
#endif
void main(){
	#ifdef PREPASS
	gl_Position=u_transform*vec4(a_pos,1.);
	#elif defined(MINI)
	// Key light just below the shop ceiling.
	vec2 p=a_pos.xy+vec2(.48,-.41)*a_pos.z;
	gl_Position=vec4(p/16.,a_pos.z>7.95?-2.:-a_pos.z*.1,1.);
	#else
	vec2 p=a_pos.xy+u_sun_slope*a_pos.z;
	gl_Position=vec4((p-u_shadow_center)/32.,-a_pos.z*.1,1.);
	#endif
}
#endif
#ifdef FRAGMENT_SHADER
void main(){}
#endif
