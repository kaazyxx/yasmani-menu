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
	static var X = 72.0;
	static var Y = 72.0;
	static inline var W = 460.0;
	static inline var BANNER_H = 96.0;
	static inline var ACCENT_H = 4.0;
	static inline var SUB_H = 36.0;
	static inline var ROW_H = 36.0;
	static inline var FOOT_H = 26.0;
	static inline var PAD = 14.0;
	static inline var MAX_ROWS = 10;
	/** The whole menu is drawn at this size, growing from its top-left corner. */
	public static var SCALE = 1.5;
	/** Look set by `yasmani_style` (flags: 1 description, 2 footer, 4 counter, 8 logo, 16 banner gradient, 32 centred labels, 64 bold options). */
	static var FLAGS = 1 | 2 | 4 | 8 | 16;

	static var NAME = "YASMANI";
	// Brand colours, taken from the Projet Yasmani logo (branding/yasmani-logo.svg).
	static var SUN_TOP = 0x0B76E0;
	static var SUN_MID = 0x7B4FD8;
	static var SUN_PINK = 0xF0287A;
	static var SUN_RED = 0xFF5F5A;
	static var SUN_LOW = 0xFF9A3C;
	static var OUTLINE = 0x1C0430;
	static var RIM = 0x5B2AA3;
	static var ACCENT = 0xF0287A;
	static var ACCENT_DARK = 0xB0136F;
	static var ACCENT_2 = 0xFF9A3C;
	static var BANNER_TOP = 0x140A2A;
	static var BANNER_BOTTOM = 0x07030F;
	static var PANEL = 0x0B0716;
	static var PANEL_ALPHA = 0.86;
	static var ROW_ALT = 0x140B26;
	static var HIGHLIGHT = 0xF2F2F2;
	static var TEXT = 0xF2F2F2;
	static var TEXT_DIM = 0x9A93B0;
	static var TEXT_DARK = 0x0C0C0C;
	static var RULE = 0x2A1F45;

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
		if (FLAGS & 16 != 0) vgradient(X, y, W, BANNER_H, BANNER_TOP, BANNER_BOTTOM) else rect(X, y, W, BANNER_H, BANNER_TOP, 1.0);
		rect(X, y, 4, BANNER_H, ACCENT, 1.0);
		if (FLAGS & 8 != 0) brushY(X + 10, y + 8, 0.092);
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
		place(counter, X + W - PAD - 90, y + 8, 90, SUB_H, FLAGS & 4 != 0 ? counterText : "");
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
		place(footer, X, y + 4, W, FOOT_H, FLAGS & 2 != 0 ? NAME + "  ·  " + (counterText == null ? "" : counterText) : "");
		y += FOOT_H;

		var hasDescription = FLAGS & 1 != 0 && descriptionText != null && descriptionText != "";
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

	/**
	 * Menu look, set by the trainer's Settings > Theme (all colours 0xRRGGBB; position in stage
	 * pixels; scale and panel alpha in hundredths). Takes effect at the next `yasmani_set`.
	 */
	@:keep public function yasmani_style(x:Int, y:Int, scale:Int, accent:Int, accent2:Int, bannerTop:Int, bannerBottom:Int,
			panel:Int, panelAlpha:Int, highlight:Int, textColor:Int, textDim:Int, rowAlt:Int, flags:Int, name:String):Bool {
		X = x;
		Y = y;
		SCALE = scale / 100.0;
		ACCENT = accent;
		ACCENT_DARK = accent;
		ACCENT_2 = accent2;
		BANNER_TOP = bannerTop;
		BANNER_BOTTOM = bannerBottom;
		PANEL = panel;
		PANEL_ALPHA = panelAlpha / 100.0;
		HIGHLIGHT = highlight;
		TEXT = textColor;
		TEXT_DIM = textDim;
		ROW_ALT = rowAlt;
		FLAGS = flags;
		if (FLAGS & 128 != 0) {
			SUN_TOP = accent;
			SUN_MID = accent;
			SUN_PINK = accent;
			SUN_RED = accent2;
			SUN_LOW = accent2;
		}
		if (name != null && name != "") NAME = name;
		scaleX = scaleY = SCALE;
		this.x = X * (1 - SCALE);
		this.y = Y * (1 - SCALE);
		var align = FLAGS & 32 != 0 ? TextFormatAlign.CENTER : TextFormatAlign.LEFT;
		for (t in labels) {
			var f = t.defaultTextFormat;
			f.align = align;
			f.font = FLAGS & 64 != 0 ? bold : regular;
			t.defaultTextFormat = f;
		}
		var tf = sub.defaultTextFormat;
		tf.color = ACCENT;
		sub.defaultTextFormat = tf;
		var tg = tag.defaultTextFormat;
		tg.color = ACCENT_2;
		tag.defaultTextFormat = tg;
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

/**
 * HUD drawn by the trainer even with the menu closed (Settings > HUD): one item per line,
 * fields separated by tabs, stage pixels (1920x1080):
 *   `cross 	 style(1 dot, 2 cross, 3 tactical, 4 circle) 	 colour`
 *   `bars 	 height`                        (cinema letterbox)
 *   `clock 	 x 	 y 	 radius 	 hour 	 minute 	 colour`   (analogue face)
 *   `text 	 x 	 y 	 size 	 colour 	 text`
 */
class HudLayer extends Sprite {
	var g:Shape;
	var texts:Array<TextField> = [];
	var font:String;

	public function new(font:String) {
		super();
		this.font = font;
		g = new Shape();
		addChild(g);
	}

	@:keep public function yasmani_hud(spec:String):Bool {
		g.graphics.clear();
		for (t in texts) t.visible = false;
		var used = 0;
		var lines = spec == null || spec == "" ? [] : spec.split("
");
		for (line in lines) {
			var f = line.split("	");
			switch (f[0]) {
				case "cross":
					var c = Std.parseInt(f[2]);
					var cx = 960.0, cy = 540.0;
					switch (Std.parseInt(f[1])) {
						case 1:
							g.graphics.beginFill(c, 0.9);
							g.graphics.drawCircle(cx, cy, 3);
							g.graphics.endFill();
						case 2:
							g.graphics.lineStyle(2, c, 0.9);
							g.graphics.moveTo(cx - 12, cy); g.graphics.lineTo(cx + 12, cy);
							g.graphics.moveTo(cx, cy - 12); g.graphics.lineTo(cx, cy + 12);
							g.graphics.lineStyle();
						case 3:
							g.graphics.lineStyle(2, c, 0.9);
							g.graphics.moveTo(cx - 18, cy); g.graphics.lineTo(cx - 6, cy);
							g.graphics.moveTo(cx + 6, cy); g.graphics.lineTo(cx + 18, cy);
							g.graphics.moveTo(cx, cy - 18); g.graphics.lineTo(cx, cy - 6);
							g.graphics.moveTo(cx, cy + 6); g.graphics.lineTo(cx, cy + 18);
							g.graphics.lineStyle();
							g.graphics.beginFill(c, 0.9);
							g.graphics.drawCircle(cx, cy, 1.5);
							g.graphics.endFill();
						default:
							g.graphics.lineStyle(2, c, 0.9);
							g.graphics.drawCircle(cx, cy, 10);
							g.graphics.lineStyle();
					}
				case "bars":
					var h = Std.parseFloat(f[1]);
					g.graphics.beginFill(0x000000, 1.0);
					g.graphics.drawRect(0, 0, 1920, h);
					g.graphics.drawRect(0, 1080 - h, 1920, h);
					g.graphics.endFill();
				case "clock":
					var x = Std.parseFloat(f[1]), y = Std.parseFloat(f[2]), r = Std.parseFloat(f[3]);
					var hh = Std.parseFloat(f[4]), mm = Std.parseFloat(f[5]), c = Std.parseInt(f[6]);
					g.graphics.beginFill(0x000000, 0.45);
					g.graphics.drawCircle(x, y, r);
					g.graphics.endFill();
					g.graphics.lineStyle(2, c, 0.9);
					g.graphics.drawCircle(x, y, r);
					for (k in 0...12) {
						var a = k * Math.PI / 6;
						g.graphics.moveTo(x + Math.sin(a) * r * 0.85, y - Math.cos(a) * r * 0.85);
						g.graphics.lineTo(x + Math.sin(a) * r * 0.95, y - Math.cos(a) * r * 0.95);
					}
					var ah = (hh % 12 + mm / 60) * Math.PI / 6, am = mm * Math.PI / 30;
					g.graphics.lineStyle(3, c, 1.0);
					g.graphics.moveTo(x, y); g.graphics.lineTo(x + Math.sin(ah) * r * 0.5, y - Math.cos(ah) * r * 0.5);
					g.graphics.lineStyle(2, c, 1.0);
					g.graphics.moveTo(x, y); g.graphics.lineTo(x + Math.sin(am) * r * 0.8, y - Math.cos(am) * r * 0.8);
					g.graphics.lineStyle();
				case "text":
					if (used >= texts.length) {
						var t = new TextField();
						t.embedFonts = true;
						t.selectable = false;
						t.autoSize = TextFieldAutoSize.LEFT;
						addChild(t);
						texts.push(t);
					}
					var t = texts[used++];
					t.defaultTextFormat = new TextFormat(font, Std.parseInt(f[3]), Std.parseInt(f[4]));
					t.x = Std.parseFloat(f[1]);
					t.y = Std.parseFloat(f[2]);
					t.text = f.length > 5 ? f[5] : "";
					t.visible = true;
				default:
			}
		}
		visible = lines.length > 0;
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
		var hud = new HudLayer(new MenuFont().fontName);
		var root:Dynamic = flash.Lib.current;
		root.addChild(images);
		root.addChild(hud);
		root.addChild(m);
		root.yasmani_images = images.yasmani_images;
		root.yasmani_set = m.yasmani_set;
		root.yasmani_hide = m.yasmani_hide;
		root.yasmani_style = m.yasmani_style;
		root.yasmani_hud = hud.yasmani_hud;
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
