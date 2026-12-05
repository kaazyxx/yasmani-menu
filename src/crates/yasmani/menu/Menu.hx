// The Yasmani menu movie: draws a `yasmani::menu::View` in the style of the game's own menus. Yasmani
// calls `root.yasmani_set(...)` whenever the view changes and `root.yasmani_hide()` when the menu
// closes; the game draws the movie every frame by itself.
//
// Build: ./build.sh (needs Haxe 4); the output is committed as menu.swf. Preview with sample data:
// ./build.sh -D yasmani_preview_main (or _spawn), then open menu.swf in any SWF player.

import flash.display.GradientType;
import flash.display.Loader;
import flash.display.Shape;
import flash.display.Sprite;
import flash.text.Font;
import flash.text.TextField;
import flash.text.TextFieldAutoSize;
import flash.text.TextFormat;
import flash.text.TextFormatAlign;
import flash.events.Event;
import flash.net.URLRequest;

@:font("DejaVuSans.ttf", "\u0020-\u007E\u00A0-\u00FF\u2026\u203A")
class MenuFont extends Font {}

@:font("DejaVuSans-Bold.ttf", "\u0020-\u007E\u00A0-\u00FF\u2026\u203A")
class MenuFontBold extends Font {}

class MenuView extends Sprite {
	// Yasmani: a clean GTA-style mod menu. Stage pixels (the stage is 1920x1080).
	static inline var X = 72.0;
	static inline var Y = 72.0;
	static inline var W = 460.0;
	static inline var BANNER_H = 96.0;
	static inline var ACCENT_H = 4.0;
	static inline var SUB_H = 36.0;
	static inline var ROW_H = 36.0;
	static inline var FOOT_H = 26.0;
	static inline var PAD = 14.0;
	static inline var MAX_ROWS = 10;
	/** The whole menu is drawn at this size, growing from its top-left corner. */
	public static inline var SCALE = 1.5;

	static inline var NAME = "YASMANI";
	// Brand colours, taken from the Projet Yasmani logo (branding/yasmani-logo.svg).
	static inline var SUN_TOP = 0x0B76E0;
	static inline var SUN_MID = 0x7B4FD8;
	static inline var SUN_PINK = 0xF0287A;
	static inline var SUN_RED = 0xFF5F5A;
	static inline var SUN_LOW = 0xFF9A3C;
	static inline var OUTLINE = 0x1C0430;
	static inline var RIM = 0x5B2AA3;
	static inline var ACCENT = 0xF0287A;
	static inline var ACCENT_DARK = 0xB0136F;
	static inline var ACCENT_2 = 0xFF9A3C;
	static inline var BANNER_TOP = 0x140A2A;
	static inline var BANNER_BOTTOM = 0x07030F;
	static inline var PANEL = 0x0B0716;
	static inline var PANEL_ALPHA = 0.86;
	static inline var ROW_ALT = 0x140B26;
	static inline var HIGHLIGHT = 0xF2F2F2;
	static inline var TEXT = 0xF2F2F2;
	static inline var TEXT_DIM = 0x9A93B0;
	static inline var TEXT_DARK = 0x0C0C0C;
	static inline var RULE = 0x2A1F45;

	var bg:Shape;
	var title:TextField;
	var tag:TextField;
	var sub:TextField;
	var counter:TextField;
	var labels:Array<TextField> = [];
	var details:Array<TextField> = [];
	var footer:TextField;
	var description:TextField;
	var regular:String;
	var bold:String;

	public function new() {
		super();
		Font.registerFont(MenuFont);
		Font.registerFont(MenuFontBold);
		regular = new MenuFont().fontName;
		bold = new MenuFontBold().fontName;
		bg = new Shape();
		addChild(bg);
		title = text(bold, 44, TEXT, TextFormatAlign.LEFT);
		tag = text(regular, 12, ACCENT_2, TextFormatAlign.RIGHT);
		sub = text(bold, 16, ACCENT, TextFormatAlign.LEFT);
		counter = text(regular, 16, TEXT_DIM, TextFormatAlign.RIGHT);
		for (i in 0...MAX_ROWS) {
			labels.push(text(regular, 19, TEXT, TextFormatAlign.LEFT));
			details.push(text(bold, 16, TEXT, TextFormatAlign.RIGHT));
		}
		footer = text(regular, 13, TEXT_DIM, TextFormatAlign.CENTER);
		description = text(regular, 16, TEXT, TextFormatAlign.LEFT);
		description.wordWrap = true;
		description.multiline = true;
		scaleX = scaleY = SCALE;
		x = X * (1 - SCALE);
		y = Y * (1 - SCALE);
		visible = false;
	}

	function text(font:String, size:Int, color:Int, align:TextFormatAlign):TextField {
		var t = new TextField();
		t.embedFonts = true;
		t.selectable = false;
		t.defaultTextFormat = new TextFormat(font, size, color, null, null, null, null, null, align);
		addChild(t);
		return t;
	}

	function place(t:TextField, x:Float, y:Float, w:Float, h:Float, s:String, ?color:Int) {
		t.x = x;
		t.y = y;
		t.width = w;
		t.height = h;
		t.text = s;
		if (color != null) t.textColor = color;
	}

	function rect(x:Float, y:Float, w:Float, h:Float, color:Int, alpha:Float) {
		bg.graphics.beginFill(color, alpha);
		bg.graphics.drawRect(x, y, w, h);
		bg.graphics.endFill();
	}

	function vgradient(x:Float, y:Float, w:Float, h:Float, top:Int, bottom:Int) {
		var m = new flash.geom.Matrix();
		m.createGradientBox(w, h, Math.PI / 2, x, y);
		bg.graphics.beginGradientFill(flash.display.GradientType.LINEAR, [top, bottom], [1.0, 1.0], [0, 255], m);
		bg.graphics.drawRect(x, y, w, h);
		bg.graphics.endFill();
	}

	function hgradient(x:Float, y:Float, w:Float, h:Float) {
		var m = new flash.geom.Matrix();
		m.createGradientBox(w, h, 0, x, y);
		bg.graphics.beginGradientFill(flash.display.GradientType.LINEAR,
			[SUN_TOP, SUN_MID, SUN_PINK, SUN_RED, SUN_LOW], [1.0, 1.0, 1.0, 1.0, 1.0], [0, 64, 140, 200, 255], m);
		bg.graphics.drawRect(x, y, w, h);
		bg.graphics.endFill();
	}

	/**
	 * The Projet Yasmani logo's brush "Y", drawn from the logo's own SVG paths (branding/yasmani-logo.svg):
	 * three round-capped strokes (two arms, then the tail), each a filled polygon so the sunset
	 * gradient fills it. Drawn three times, narrower each time: dark outline, purple rim, colour.
	 */
	function brushY(x:Float, y:Float, k:Float) {
		// Endpoints and half-widths in the logo's 1024-unit space (SVG: stroke widths 190 / 146 / 112).
		var strokes = [
			{ax: 318.0, ay: 250.0, cx: 372.0, cy: 360.0, bx: 492.0, by: 575.0},
			{ax: 742.0, ay: 178.0, cx: 660.0, cy: 330.0, bx: 492.0, by: 575.0},
			{ax: 492.0, ay: 575.0, cx: 476.0, cy: 640.0, bx: 452.0, by: 760.0}
		];
		var passes = [
			{hw: 95.0, color: OUTLINE, fill: false},
			{hw: 73.0, color: RIM, fill: false},
			{hw: 56.0, color: 0, fill: true}
		];
		for (pass in passes) {
			if (pass.fill) {
				var m = new flash.geom.Matrix();
				m.createGradientBox(600 * k, 620 * k, Math.PI / 2, x + 180 * k, y + 160 * k);
				bg.graphics.beginGradientFill(GradientType.LINEAR, [SUN_TOP, SUN_MID, SUN_PINK, SUN_LOW],
					[1.0, 1.0, 1.0, 1.0], [0, 95, 175, 255], m);
			} else {
				bg.graphics.beginFill(pass.color, 1.0);
			}
			for (st in strokes) strokeShape(st.ax, st.ay, st.cx, st.cy, st.bx, st.by, pass.hw * k, x, y, k);
			bg.graphics.endFill();
		}
	}

	/** A quadratic stroke as a filled polygon: the curve offset both sides, round caps at both ends. */
	function strokeShape(ax:Float, ay:Float, cx:Float, cy:Float, bx:Float, by:Float, hw:Float, ox:Float, oy:Float, k:Float) {
		var N = 16;
		var left:Array<Float> = [], right:Array<Float> = [];
		for (i in 0...N + 1) {
			var t = i / N;
			var px = (1 - t) * (1 - t) * ax + 2 * (1 - t) * t * cx + t * t * bx;
			var py = (1 - t) * (1 - t) * ay + 2 * (1 - t) * t * cy + t * t * by;
			var tx = 2 * (1 - t) * (cx - ax) + 2 * t * (bx - cx);
			var ty = 2 * (1 - t) * (cy - ay) + 2 * t * (by - cy);
			var len = Math.sqrt(tx * tx + ty * ty);
			if (len < 1e-6) len = 1.0;
			var nx = -ty / len * hw, ny = tx / len * hw;
			left.push(ox + px * k + nx); left.push(oy + py * k + ny);
			right.push(ox + px * k - nx); right.push(oy + py * k - ny);
		}
		var g = bg.graphics;
		g.moveTo(left[0], left[1]);
		for (i in 1...N + 1) g.lineTo(left[2 * i], left[2 * i + 1]);
		// round cap at b (sweep from the left side round to the right side, through the tangent)
		var bcx = ox + bx * k, bcy = oy + by * k;
		var tanB = Math.atan2(by - cy, bx - cx);
		for (a in 1...8) {
			var ang = tanB - Math.PI / 2 + a * Math.PI / 8;
			g.lineTo(bcx + Math.cos(ang) * hw, bcy + Math.sin(ang) * hw);
		}
		g.lineTo(right[2 * N], right[2 * N + 1]);
		for (i in 1...N + 1) g.lineTo(right[2 * (N - i)], right[2 * (N - i) + 1]);
		// round cap at a
		var acx = ox + ax * k, acy = oy + ay * k;
		var tanA = Math.atan2(cy - ay, cx - ax);
		for (a in 1...8) {
			var ang2 = tanA + Math.PI / 2 + a * Math.PI / 8;
			g.lineTo(acx + Math.cos(ang2) * hw, acy + Math.sin(ang2) * hw);
		}
		g.lineTo(left[0], left[1]);
	}

	/**
	 * Shows the menu.
	 * - `rows`: one row per line; each line is `kind \t label \t detail`, kind being `a` (action),
	 *   `s` (submenu), `0` / `1` (toggle off / on).
	 * - `highlighted`: index into `rows`, or -1.
	 * - `search`: the search text, or null for a page without a search field.
	 */
	@:keep public function yasmani_set(titleText:String, search:String, counterText:String, rows:String, highlighted:Int,
			descriptionText:String):Bool {
		bg.graphics.clear();
		var y = Y;

		// Banner: the menu's name beside the brush "Y" of the logo, on a dark violet gradient.
		vgradient(X, y, W, BANNER_H, BANNER_TOP, BANNER_BOTTOM);
		rect(X, y, 4, BANNER_H, ACCENT, 1.0);
		brushY(X + 10, y + 8, 0.092);
		place(title, X + 78, y + 14, W - 92, 60, NAME);
		place(tag, X + 78, y + BANNER_H - 26, W - 92, 20, "MOD MENU  ·  PROJET YASMANI");
		y += BANNER_H;
		hgradient(X, y, W, ACCENT_H);
		y += ACCENT_H;

		// Page bar: the page's name (or the search), the position on the right.
		rect(X, y, W, SUB_H, PANEL, 0.95);
		var page = titleText == null || titleText == "" || titleText == "YASMANI" ? "MAIN MENU" : titleText.toUpperCase();
		var subText = search == null ? page : "SEARCH: " + search.toUpperCase() + "_";
		place(sub, X + PAD, y + 8, W - 2 * PAD - 90, SUB_H, subText);
		place(counter, X + W - PAD - 90, y + 8, 90, SUB_H, counterText);
		y += SUB_H;
		rect(X, y, W, 1, RULE, 1.0);
		y += 1;

		var lines = rows == null || rows == "" ? [] : rows.split("\n");
		for (i in 0...MAX_ROWS) {
			var on = i < lines.length;
			labels[i].visible = on;
			details[i].visible = on;
			if (!on) continue;
			var f = lines[i].split("\t");
			var kind = f[0];
			var hi = i == highlighted;
			var color = hi ? TEXT_DARK : TEXT;
			if (hi) {
				rect(X, y, W, ROW_H, HIGHLIGHT, 1.0);
				rect(X, y, 4, ROW_H, ACCENT, 1.0);
			} else {
				rect(X, y, W, ROW_H, (i % 2 == 1) ? ROW_ALT : PANEL, PANEL_ALPHA);
			}
			var right = "";
			var rightColor = color;
			switch (kind) {
				case "s":
					right = "›";
				case "1":
					right = "ON";
					rightColor = hi ? ACCENT_DARK : ACCENT;
				case "0":
					right = "OFF";
					rightColor = hi ? 0x666666 : TEXT_DIM;
				default:
					right = f.length > 2 ? f[2] : "";
					if (!hi) rightColor = TEXT_DIM;
			}
			place(labels[i], X + PAD + 2, y + 6, W - 2 * PAD - 150, ROW_H, f.length > 1 ? f[1] : "", color);
			place(details[i], X + W - PAD - 190, y + 8, 190, ROW_H, right, rightColor);
			y += ROW_H;
		}
		if (lines.length == 0) {
			rect(X, y, W, ROW_H, PANEL, PANEL_ALPHA);
			labels[0].visible = true;
			place(labels[0], X + PAD + 2, y + 6, W - 2 * PAD, ROW_H, "No matches", TEXT_DIM);
			y += ROW_H;
		}

		// Footer: a slim bar that closes the list.
		rect(X, y, W, 1, RULE, 1.0);
		y += 1;
		rect(X, y, W, FOOT_H, PANEL, 0.95);
		place(footer, X, y + 4, W, FOOT_H, "YASMANI  ·  " + (counterText == null ? "" : counterText));
		y += FOOT_H;

		var hasDescription = descriptionText != null && descriptionText != "";
		description.visible = hasDescription;
		if (hasDescription) {
			y += 6;
			rect(X, y, W, 3, ACCENT, 1.0);
			place(description, X + PAD, y + 10, W - 2 * PAD, 60, descriptionText);
			description.autoSize = TextFieldAutoSize.LEFT;
			rect(X, y + 3, W, description.height + 16, PANEL, PANEL_ALPHA);
		}
		visible = true;
		return true;
	}

	@:keep public function yasmani_hide():Bool {
		visible = false;
		return true;
	}
}

/**
 * Images a mod shows on screen (game textures, by `img://<dictionary key>/<texture hash>`), on a
 * layer under the menu. Yasmani calls `root.yasmani_images(spec)` with the whole set whenever it
 * changes: one image per line, `url \t x \t y \t width \t height` in stage pixels (1920x1080).
 */
class ImageLayer extends Sprite {
	var shown:Map<String, Loader> = new Map();

	public function new() {
		super();
	}

	@:keep public function yasmani_images(spec:String):Bool {
		var keep = new Map<String, Bool>();
		var lines = spec == null || spec == "" ? [] : spec.split("\n");
		for (line in lines) {
			var f = line.split("\t");
			if (f.length < 5) continue;
			var key = line;
			keep.set(key, true);
			if (shown.exists(key)) continue;
			var l = new Loader();
			l.x = Std.parseFloat(f[1]);
			l.y = Std.parseFloat(f[2]);
			var w = Std.parseFloat(f[3]), h = Std.parseFloat(f[4]);
			l.contentLoaderInfo.addEventListener(Event.COMPLETE, function(_) {
				l.width = w;
				l.height = h;
			});
			l.load(new URLRequest(f[0]));
			addChild(l);
			shown.set(key, l);
		}
		for (key in [for (k in shown.keys()) k]) {
			if (!keep.exists(key)) {
				var l = shown.get(key);
				removeChild(l);
				l.unload();
				shown.remove(key);
			}
		}
		return true;
	}
}

/** Entry point: the movie's root is Haxe's boot clip, so the menu is added to it. */
class Menu {
	static function main() {
		// The movie's root is Haxe's boot clip: put the menu on it and publish the two entry points
		// there, as `root.yasmani_set` / `root.yasmani_hide` (fields MenuBuild adds to it).
		var m = new MenuView();
		var images = new ImageLayer();
		var root:Dynamic = flash.Lib.current;
		root.addChild(images);
		root.addChild(m);
		root.yasmani_images = images.yasmani_images;
		root.yasmani_set = m.yasmani_set;
		root.yasmani_hide = m.yasmani_hide;
		#if yasmani_preview_images
		images.yasmani_images("https://example.org/x.png\t100\t100\t256\t256");
		#end
		#if yasmani_preview_main
		m.yasmani_set("YASMANI", null, "1/2", "s\tSpawn vehicle\t\n1\tInvincible\t", 0, "Pick a vehicle to spawn next to you.");
		#elseif yasmani_preview_spawn
		m.yasmani_set("Spawn vehicle", "ban", "2/4",
			"a\tBanshee\tBravado\na\tBanshee 900R\tBravado\na\tBanshee GTS\tBravado\na\tBandito\tBF", 1, "");
		#end
	}
}
