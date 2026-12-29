#version unified 330 core, 300 es
#ifdef GLSL_ES
precision highp float;
precision highp int;
precision highp sampler2D;
#endif
VARYING vec3 pos;
VARYING vec3 normal;
VARYING vec4 paint;
VARYING vec3 surface;
uniform int u_reflect;
#ifdef VERTEX_SHADER
in vec3 a_pos;
in vec3 a_normal;
in vec4 a_paint;
in vec3 a_surface;
uniform mat4 u_transform;
uniform vec3 u_offset;
uniform vec2 u_rotation;
void main(){
	mat2 turn=mat2(u_rotation,vec2(-u_rotation.y,u_rotation.x));
	pos=vec3(turn*a_pos.xy,a_pos.z);
	normal=vec3(turn*a_normal.xy,a_normal.z);
	paint=a_paint;
	surface=a_surface;
	vec3 p=pos+u_offset;
	if(u_reflect==1) p.z=-p.z;
	gl_Position=u_transform*vec4(p,1.);
}
#endif
#ifdef FRAGMENT_SHADER
#include "grain.glsl"
uniform sampler2D u_shadow;
uniform vec3 u_eye;
uniform float u_time;
uniform float u_dim;
out vec4 frag;
float visible(vec3 p){
	vec2 st=(p.xy+vec2(.48,-.41)*p.z)/32.+.5;
	float light=0.;
	for(int x=-1;x<=1;x++)for(int y=-1;y<=1;y++){
		float d=texture(u_shadow,st+vec2(float(x),float(y))*.00056).r;
		light+=step(.5-p.z*.05-.0013,d);
	}
	return light/9.;
}
void main(){
	vec3 n=normalize(normal);
	vec3 eye=u_eye;
	if(u_reflect==1) eye.z=-eye.z;
	vec3 v=normalize(eye-pos);
	if(dot(n,v)<0.)n=-n;
	vec3 l=normalize(vec3(-.48,.41,1.));
	float sun=visible(pos);
	float key=max(0.,dot(n,l));
	float fill=max(0.,dot(n,normalize(vec3(-.37,.85,.66))));
	float rim=pow(max(0.,1.-dot(v,n)),3.);
	float gloss=pow(max(0.,dot(normalize(v+vec3(-.4,.4,1.)),n)),34.);
	vec3 c=modelPaint(paint.rgb,surface.xy,int(surface.z+.5));
	vec3 light=vec3(.59,.57,.70)+.12*n.z+.23*fill*vec3(1.,.92,.8)+sun*key*vec3(.36,.34,.26);
	light*=.79+.21*sun;
	c=c*light+vec3(.09,.12,.19)*rim+gloss*vec3(.19,.16,.13);
	c=mix(c,paint.rgb*(1.16+.38*sin(u_time*5.+pos.x*3.)),paint.a);
	c=mix(c,vec3(.073,.057,.21),u_dim);
	frag=vec4(c,1.);
}
#endif
