// Coordinates arrive in texels. Hold each center until the screen pixel
// straddles a seam, then blend across it. At 1:1 or smaller, stay linear.
vec2 pixelArtTexels(vec2 p){
	vec2 seam=floor(p+.5);
	vec2 footprint=clamp(fwidth(p),vec2(1e-6),vec2(1.));
	return seam+clamp((p-seam)/footprint,-.5,.5);
}

vec4 sampleSprite(sampler2D atlas,vec2 uv,vec2 frameX){
	vec2 p=pixelArtTexels(uv);
	// Strips have a transparent row between them, but adjacent frames touch.
	p.x=clamp(p.x,frameX.x+.5,frameX.y-.5);
	vec4 c=texture(atlas,p/vec2(textureSize(atlas,0)));
	// Transparent texels are black. Recover straight color for lighting and blending.
	c.rgb/=max(c.a,1./255.);
	return c;
}

vec3 sampleTile(sampler2D tiles,vec2 cell,vec2 p){
	vec2 texels=cell+clamp(p,vec2(.5),vec2(31.5));
	return texture(tiles,texels/vec2(textureSize(tiles,0))).rgb;
}
