import haxe.macro.Context;
import haxe.macro.Expr;

/** Gives the movie's root (Haxe's boot clip) the fields Yasmani calls, `yasmani_set`, `yasmani_hide`, `yasmani_images` and `yasmani_style`. */
class MenuBuild {
	public static macro function rootFields():Array<Field> {
		var fields = Context.getBuildFields();
		for (name in ["yasmani_set", "yasmani_hide", "yasmani_images", "yasmani_style", "yasmani_hud"])
			fields.push({name: name, access: [APublic], kind: FVar(macro :Dynamic), pos: Context.currentPos()});
		return fields;
	}
}
