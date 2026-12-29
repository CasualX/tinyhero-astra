#version unified 330 core, 300 es
#ifdef GLSL_ES
precision highp float;
precision highp int;
precision highp sampler2D;
#endif

VARYING vec4 paint;
VARYING float height;
VARYING vec2 uv;
VARYING float kind;
#ifdef ACTORS
flat VARYING vec2 frameX;
#endif

#ifdef VERTEX_SHADER
uniform mat4 u_transform;
uniform float u_plane;
uniform vec2 u_sun_slope;
in vec3 a_pos;
in vec3 a_normal;
#ifdef INSTANCED
in vec3 a_origin;
#endif
#ifdef ACTORS
in vec2 a_uv;
in vec2 a_frame_x;
in float a_kind;
in vec4 a_tint;
#else
uniform int u_world;
in vec4 a_surface;
in vec3 a_color;
#endif

void main(){
	vec3 p=a_pos;
#ifdef INSTANCED
	p+=a_origin;
#endif
	height=p.z-u_plane;
	p.z=u_plane-height;
#ifdef ACTORS
	// A sprite faces the reflected camera, still hinged at its feet.
	// Mirroring only Z would leave the tilted card pointing uphill.
	if(a_kind==0.) p.y-=2.*a_normal.y;
	uv=a_uv;
	frameX=a_frame_x;
	kind=a_kind;
	paint=a_tint;
#else
	// Raised props only. Include the printed faces of alphabet blocks
	// and upright cards so they do not reflect as hollow frames.
	bool printed=a_surface.x==19. || a_surface.x==20.;
	if(a_surface.x>0. && !printed){
		gl_Position=vec4(0.,0.,-2.,1.);
		return;
	}
	float light=.72+.35*max(0.,dot(a_normal,normalize(vec3(-u_sun_slope,1.))));
	paint=vec4(a_color*light,0.);
	uv=vec2(0.);
	kind=0.;
	if(a_surface.x==20.){
		uv=a_surface.zw;
		kind=a_surface.y;
		paint=vec4(a_color+float(u_world*768),light);
	}else if(printed){
		int id=int(a_color.x)+u_world*768;
		uv=vec2(id%64,id/64)*32.+clamp(a_surface.zw*32.,vec2(.01),vec2(31.99));
		paint=vec4(vec3(light),1.);
	}
#endif
	gl_Position=u_transform*vec4(p,1.);
}
#endif

#ifdef FRAGMENT_SHADER
#include "pixelart.glsl"
#ifdef ACTORS
uniform sampler2D u_atlas;
#else
uniform sampler2D u_tiles;
#include "playing_card.glsl"
#endif
out vec4 frag;
void main(){
	if(height<0.) discard;
	vec3 c=paint.rgb;
	float fade=.40;
#ifdef ACTORS
	if(kind==0.){
		vec4 texel=sampleSprite(u_atlas,uv,frameX);
		if(texel.a<.5) discard;
		c=texel.rgb;
		// Tilted sprites gain less world height than upright models.
		fade=.67;
	}else if(kind<3.5) discard;
	c=mix(c,vec3(1.),paint.a);
#else
	if(kind>.5) c=deckFace(uv,int(kind+.5),paint.rgb)*paint.a;
	else if(paint.a>.5){
		vec2 cell=floor(uv/32.)*32.;
		c*=sampleTile(u_tiles,cell,pixelArtTexels(uv-cell));
	}
#endif
	// Premultiply to keep softened silhouettes free of black fringes.
	float opacity=exp(-fade*height);
	frag=vec4(c*opacity,opacity);
}
#endif
