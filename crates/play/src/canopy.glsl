// Projected along the sun ray, so the same opening crosses a crown,
// the trunk below it and the player. The tips sway more than the boughs.
float canopy(vec2 p){
	vec2 q=mat2(.84,-.54,.54,.84)*p;
	vec2 wind=sin(q.yx*vec2(.73,.41)+u_time*vec2(1.05,.72));
	float crown=noise(q*vec2(.22,.34)+wind*.028);
	vec2 frond=q+wind*.18;
	float leaves=noise(frond*vec2(.93,2.1)+crown);
	float tips=noise((frond.yx+wind*.064)*vec2(2.6,4.1)+leaves*.31);
	return 1.-smoothstep(.46,.66,.54*crown+.30*leaves+.16*tips);
}
