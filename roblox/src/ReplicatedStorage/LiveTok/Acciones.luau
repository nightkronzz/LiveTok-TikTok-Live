--!strict
-- Acciones que puede mandar LiveTok. La lista tiene que coincidir con rust/src/roblox.rs y public/roblox.js.
local Acciones = {}

export type Evento = { a: string, n: number, s: string, by: string }

-- mala = true: el escudo la bloquea. %d = cantidad, %u = unidad del juego (escalones o segundos).
Acciones.lista = {
	subir = { nombre = "te da +%d %u", icono = "🚀" },
	bajar = { nombre = "te quita %d %u", icono = "🥊", mala = true },
	inicio = { nombre = "te manda al inicio", icono = "⏮", mala = true },
	final = { nombre = "te lleva a la meta", icono = "🏁" },
	escudo = { nombre = "te da un escudo ×%d", icono = "🛡" },
	turbo = { nombre = "te da turbo %d s", icono = "⚡" },
	lento = { nombre = "te frena %d s", icono = "🐌", mala = true },
	supersalto = { nombre = "súper salto %d s", icono = "🦘" },
	gravedad = { nombre = "gravedad lunar %d s", icono = "🌙" },
	congelar = { nombre = "te congela %d s", icono = "🧊", mala = true },
	invertir = { nombre = "controles al revés %d s", icono = "🔀", mala = true },
	niebla = { nombre = "niebla %d s", icono = "🌫", mala = true },
	temblor = { nombre = "terremoto %d s", icono = "🏚", mala = true },
	empujon = { nombre = "te empuja", icono = "💥", mala = true },
	lluvia = { nombre = "lluvia de %d objetos", icono = "🛢", mala = true },
	tnt = { nombre = "lanza TNT", icono = "🧨", mala = true },
	confeti = { nombre = "lanza confeti", icono = "🎉" },
	-- Desastres naturales
	tornado = { nombre = "tornado %d s", icono = "🌪", mala = true },
	tsunami = { nombre = "¡tsunami!", icono = "🌊", mala = true },
	volcan = { nombre = "erupción %d s", icono = "🌋", mala = true },
	tormenta = { nombre = "tormenta de %d rayos", icono = "⛈", mala = true },
	meteoritos = { nombre = "%d meteoritos", icono = "☄", mala = true },
	ventisca = { nombre = "ventisca %d s", icono = "❄", mala = true },
	-- Poderes estilo anime (nombres y diseños propios)
	esfera = { nombre = "Esfera Estelar", icono = "🔵", mala = true },
	rayoenergia = { nombre = "Rayo Destructor", icono = "🔆", mala = true },
	aura = { nombre = "Aura Dorada %d s", icono = "🔥" },
	dragon = { nombre = "Dragón Esmeralda: +%d %u", icono = "🐉" },
	puno = { nombre = "Puño Colosal", icono = "👊", mala = true },
	corte = { nombre = "Mil Cortes", icono = "🗡", mala = true },
	clones = { nombre = "%d clones de humo", icono = "👥", mala = true },
	agujero = { nombre = "Agujero Negro %d s", icono = "🕳", mala = true },
	ilusion = { nombre = "Ilusión Carmesí %d s", icono = "🌀", mala = true },
	fenix = { nombre = "Fénix: renaces donde caigas", icono = "🦅" },
	-- Otros
	rival = { nombre = "manda %d rivales", icono = "👾", mala = true },
	gigante = { nombre = "te hace gigante %d s", icono = "🦍" },
	mini = { nombre = "te hace mini %d s", icono = "🐜", mala = true },
	baile = { nombre = "te pone a bailar %d s", icono = "🕺", mala = true },
	fuegos = { nombre = "%d fuegos artificiales", icono = "🎆" },
} :: { [string]: { nombre: string, icono: string, mala: boolean? } }

-- Máximo de la cantidad según lo que significa. subir, bajar y dragon llegan hasta 1000.
local MAX = {
	escudo = 20, turbo = 60, lento = 30, supersalto = 60, gravedad = 60, congelar = 10, invertir = 30, niebla = 60, temblor = 20, lluvia = 60,
	tornado = 30, volcan = 30, tormenta = 20, meteoritos = 25, ventisca = 30, aura = 60, clones = 8, agujero = 12, ilusion = 30,
	rival = 10, gigante = 60, mini = 60, baile = 12, fuegos = 25,
} :: { [string]: number }

function Acciones.validar(e: any): Evento?
	if type(e) ~= "table" or type(e.a) ~= "string" or not Acciones.lista[e.a] then
		return nil
	end
	local n = tonumber(e.n) or 1
	if n ~= n then
		n = 1
	end
	n = math.clamp(math.floor(n + 0.5), 1, MAX[e.a] or 1000)
	return {
		a = e.a,
		n = n,
		s = if type(e.s) == "string" then string.sub(e.s, 1, 16) else "",
		by = if type(e.by) == "string" then string.sub(e.by, 1, 100) else "",
	}
end

local UNO = { escalones = "escalón", segundos = "segundo", metros = "metro", plataformas = "plataforma", fichas = "ficha" } :: { [string]: string }
function Acciones.texto(ev: Evento, unidad: string?): string
	if ev.n == 1 and unidad then
		unidad = UNO[unidad] or unidad
	end
	local t = string.gsub(Acciones.lista[ev.a].nombre, "%%d", tostring(ev.n))
	return (string.gsub(t, "%%u", unidad or "puntos"))
end

return Acciones
