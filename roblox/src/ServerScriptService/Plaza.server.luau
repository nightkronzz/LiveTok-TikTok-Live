--!nonstrict
-- Plaza de entrada: fuente en el centro y un camino hacia la arena de cada juego, con su portal.
-- Se crea en el servidor para que siempre haya suelo al aparecer. La anima el cliente (PlazaVida).
local Workspace = game:GetService("Workspace")
local ReplicatedStorage = game:GetService("ReplicatedStorage")

local LT = ReplicatedStorage:WaitForChild("LiveTok")
local Kit = require(LT:WaitForChild("Kit"))
local Juegos = require(LT:WaitForChild("Juegos"))

local Y = 8 -- altura del suelo
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material
local T = Workspace.Terrain
T:SetMaterialColor(M.Grass, C(104, 190, 84))
T:SetMaterialColor(M.LeafyGrass, C(84, 170, 78))
T:SetMaterialColor(M.Sand, C(250, 222, 160))
T:SetMaterialColor(M.Rock, C(128, 124, 146))
T:SetMaterialColor(M.Slate, C(150, 142, 172))
T:SetMaterialColor(M.Cobblestone, C(214, 200, 236))
T:SetMaterialColor(M.Pavement, C(226, 214, 244))
T:SetMaterialColor(M.Basalt, C(66, 54, 66))
T:SetMaterialColor(M.CrackedLava, C(255, 110, 40))
T:SetMaterialColor(M.Snow, C(240, 248, 255))
T:SetMaterialColor(M.Ground, C(168, 118, 78))
T.WaterColor = C(36, 160, 214)
T.WaterTransparency = 0.55
T.WaterWaveSpeed = 8

local plaza = Instance.new("Folder")
plaza.Name = "Plaza"
local portales = Instance.new("Folder")
portales.Name = "Portales"
portales.Parent = plaza
local adornos = Instance.new("Folder")
adornos.Name = "Adornos"
adornos.Parent = plaza

-- Dirección de cada arena vista desde la fuente.
local function rumbo(g: number): Vector3
	return V(math.sin(math.rad(g)), 0, -math.cos(math.rad(g)))
end
-- Nueve arenas cada 36 grados; el sur queda libre para la aparición.
local ARENAS = {
	torre = rumbo(0), autopista = rumbo(36), isla = rumbo(72), cielo = rumbo(108), parkour = rumbo(144),
	rieles = rumbo(-36), rey = rumbo(-72), bola = rumbo(-108), domino = rumbo(-144),
}
local SUELO = { torre = M.Sand, rey = M.Slate, isla = M.Ground, autopista = M.Pavement, rieles = M.Ground, cielo = M.LeafyGrass, parkour = M.Cobblestone, bola = M.Sand, domino = M.Slate }
local ARCO, PORTAL, FONDO = 76, 130, 166

local function distSeg(x: number, z: number, d: Vector3, largo: number): number
	local t = math.clamp(x * d.X + z * d.Z, 0, largo)
	return math.sqrt((x - d.X * t) ^ 2 + (z - d.Z * t) ^ 2)
end
local SUR = V(0, 0, 1)
local function camino(x: number, z: number): number
	local m = distSeg(x, z, SUR, 74)
	for _, d in ARENAS do
		m = math.min(m, distSeg(x, z, d, PORTAL))
	end
	return m
end
local function arena(x: number, z: number): (number, string)
	local m, cual = 1e9, ""
	for id, d in ARENAS do
		local q = math.sqrt((x - d.X * 118) ^ 2 + (z - d.Z * 118) ^ 2)
		if q < m then
			m, cual = q, id
		end
	end
	return m, cual
end
local function lejos(x: number, z: number, d: Vector3, k: number): number
	return math.sqrt((x - d.X * k) ^ 2 + (z - d.Z * k) ^ 2)
end
local function suave(a: number, b: number, x: number): number
	local t = math.clamp((x - a) / (b - a), 0, 1)
	return t * t * (3 - 2 * t)
end

local function altura(x: number, z: number): number
	local r = math.sqrt(x * x + z * z)
	local ang = math.atan2(z, x)
	local costa = 196 + math.noise(math.cos(ang) * 2.2, math.sin(ang) * 2.2, 3.1) * 34
	local h = Y - suave(costa - 26, costa + 26, r) * 24
	-- Lomas entre las arenas, lejos de los caminos.
	local libre = suave(16, 40, camino(x, z)) * suave(38, 62, (arena(x, z))) * suave(46, 80, r) * suave(costa - 14, costa - 60, r)
	h += libre * math.max(0, 7 + math.noise(x / 46, z / 46, 7.7) * 22)
	-- Fondos: montañita del Rey y base del volcán.
	h = math.max(h, Y + 34 * (1 - lejos(x, z, ARENAS.rey, FONDO + 6) / 34))
	h = math.max(h, Y + 27 * (1 - lejos(x, z, ARENAS.isla, FONDO + 8) / 25))
	return h
end
local function material(x: number, z: number, h: number, y: number)
	local a, cual = arena(x, z)
	if lejos(x, z, ARENAS.rey, FONDO + 6) < 30 and h > Y + 3 then
		return if h > Y + 22 then M.Snow else M.Rock
	elseif lejos(x, z, ARENAS.isla, FONDO + 8) < 26 and h > Y + 2 then
		return M.Basalt
	end
	if h < 5.5 then
		return M.Sand
	elseif a < 34 then
		return SUELO[cual]
	elseif camino(x, z) < 7.5 then
		return M.Cobblestone
	elseif h > Y + 13 then
		return M.Rock
	end
	return if math.noise(x / 22, z / 22, 1.3) > 0.12 then M.LeafyGrass else M.Grass
end
Kit.terreno({ centro = V(0, 0, 0), radio = 256, y0 = -20, y1 = 48, agua = 0, altura = altura, material = material })
Kit.mar(V(0, 0, 0), 2048, 0, 512)

local function solido(pos: Vector3, tam: Vector3, giro: number?)
	Kit.pieza({ Name = "Solido", Size = tam, CFrame = CFrame.new(pos + V(0, tam.Y / 2, 0)) * CFrame.Angles(0, giro or 0, 0), Transparency = 1, CastShadow = false, Parent = plaza })
end
-- Modelo apoyado en el terreno. nivel: calidad mínima para verlo. col: ancho del tronco que choca.
local function pon(nombre: string, x: number, z: number, giro: number, esc: any, nivel: number, col: number?, props: any?): MeshPart
	local h = altura(x, z)
	props = props or {}
	props.Parent = adornos
	if props.CastShadow == nil then
		props.CastShadow = true
	end
	local p = Kit.malla(nombre, CFrame.new(x, h - 0.15, z) * CFrame.Angles(0, math.rad(giro), 0), esc, props)
	p:SetAttribute("nivel", nivel)
	if col then
		solido(V(x, h, z), V(col, 12, col), math.rad(giro))
	end
	return p
end

-- ───────── Centro
local acostado = CFrame.Angles(0, 0, math.rad(90))
for i, d in { { 38, C(188, 170, 232) }, { 35.5, C(244, 238, 255) }, { 21, C(140, 108, 240) }, { 19.6, C(250, 246, 255) } } do
	Kit.pieza({ Name = "Piso", Size = V(4, d[1] * 2, d[1] * 2), CFrame = CFrame.new(0, Y - 1.8 + i * 0.05, 0) * acostado, Shape = Enum.PartType.Cylinder, Color = d[2], Material = M.SmoothPlastic, Parent = plaza })
end
local fuente = Kit.malla("fuente", CFrame.new(0, Y + 0.3, 0), 1.15, { CastShadow = true, Parent = plaza })
Kit.pieza({ Name = "Solido", Size = V(2.8, 26, 26), CFrame = CFrame.new(0, Y + 1.6, 0) * acostado, Shape = Enum.PartType.Cylinder, Transparency = 1, Parent = plaza })
for _, d in { { 2.35, 23.2 }, { 8.6, 11.6 }, { 12.75, 6 } } do
	Kit.humo({ Name = "Agua", Size = V(0.3, d[2], d[2]), CFrame = CFrame.new(0, Y + d[1], 0) * acostado, Shape = Enum.PartType.Cylinder, Material = M.Glass, Color = C(70, 190, 245), Transparency = 0.25, Parent = plaza })
end
local chorro = Instance.new("Attachment")
chorro.Position = V(0, 7, 0)
chorro.Parent = fuente
Kit.emisor(chorro, { tex = "gota", color = C(200, 240, 255), tam = { 0.9, 1.2, 0.5 }, transp = { 0.2, 0.3, 1 }, vida = { 1.1, 1.4 }, vel = { 19, 23 }, abre = 14, acel = V(0, -42, 0), rate = 60, luz = 0.4, rot = 0 })
local logo = Kit.malla("rayoLogo", CFrame.new(0, Y + 25, 0), 1.5, { Name = "Logo", Material = M.SmoothPlastic, Parent = plaza })
Kit.cartel(logo, "LiveTok", { ancho = 34, alto = 10, y = 14, lejos = 500, grosor = 5 })
local luz = Instance.new("PointLight")
luz.Color, luz.Range, luz.Brightness = C(255, 214, 120), 40, 1.4
luz.Parent = logo

for g = 0, 315, 45 do
	if g % 90 ~= 0 or g == 90 or g == 270 then
		local d = rumbo(g + 22)
		local p = d * 28
		Kit.malla("banco", CFrame.lookAt(V(p.X, Y + 0.35, p.Z), V(0, Y + 0.35, 0)), 1, { CastShadow = true, Parent = plaza })
		solido(V(p.X, Y, p.Z), V(6, 2.2, 2.4), math.atan2(d.X, d.Z))
	end
end

-- ───────── Aparición (sur) y tablero de ayuda
local salida = Instance.new("SpawnLocation")
salida.Name = "Aparicion"
salida.Anchored = true
salida.Size = V(10, 1, 10)
salida.CFrame = CFrame.new(0, Y + 0.1, 62)
salida.Transparency = 1
salida.CanCollide = false
salida.Neutral = true
salida.Duration = 0
salida.Parent = plaza
Kit.humo({ Name = "Sello", Size = V(16, 0.1, 16), CFrame = CFrame.new(0, Y + 0.35, 62), Transparency = 1, Parent = plaza }).Name = "Sello"
do
	local d = Instance.new("Decal")
	d.Texture, d.Face, d.Color3 = Kit.tex.sello, Enum.NormalId.Top, C(140, 90, 255)
	d.Parent = plaza:FindFirstChild("Sello")
end
local function letrero(pos: Vector3, mira: Vector3, titulo: string, color: Color3, esc: number)
	local cf = CFrame.lookAt(pos, V(mira.X, pos.Y, mira.Z))
	local m = Kit.malla("letrero", cf, esc, { CastShadow = true, Parent = plaza })
	local tabla = Kit.humo({ Name = "Texto", Size = V(19, 4.8, 1.24) * esc, CFrame = cf * CFrame.new(0, 11.4 * esc, 0), Transparency = 1, Parent = plaza })
	Kit.rotulo(tabla, titulo, color)
	Kit.rotulo(tabla, titulo, color, Enum.NormalId.Back)
	for _, x in { -10.5, 10.5 } do
		local q = (cf * CFrame.new(x * esc, 0, 0)).Position
		solido(q, V(2.4, 14, 2.4) * esc)
	end
	return m
end
letrero(V(0, Y, 44), V(0, Y, 80), "¡BIENVENIDO!", C(255, 226, 92), 1)

local ayuda = Kit.humo({ Name = "Ayuda", Size = V(17, 9.5, 0.6), CFrame = CFrame.lookAt(V(-19, Y + 6.6, 56), V(-4, Y + 6.6, 68)), Color = C(44, 30, 78), Parent = plaza })
Kit.pieza({ Size = V(18, 10.5, 0.5), CFrame = ayuda.CFrame * CFrame.new(0, 0, 0.4), Color = C(150, 105, 70), Material = M.Wood, Parent = plaza })
for _, x in { -7, 7 } do
	Kit.pieza({ Size = V(1, 6, 1), CFrame = ayuda.CFrame * CFrame.new(x, -6, 0.5), Color = C(120, 80, 52), Material = M.Wood, Parent = plaza })
end
do
	local g = Instance.new("SurfaceGui")
	g.SizingMode, g.PixelsPerStud, g.LightInfluence = Enum.SurfaceGuiSizingMode.PixelsPerStud, 40, 0
	local filas = { { "CÓMO JUGAR", Enum.Font.LuckiestGuy, C(255, 226, 92), 0.2 }, { "1. Entra al portal del juego que quieras", Enum.Font.FredokaOne, C(255, 255, 255), 0.17 }, { "2. En LiveTok elige ese mismo juego", Enum.Font.FredokaOne, C(255, 255, 255), 0.17 }, { "3. Copia su código y pégalo al llegar", Enum.Font.FredokaOne, C(255, 255, 255), 0.17 }, { "¡Y que tus espectadores hagan el resto!", Enum.Font.FredokaOne, C(150, 226, 255), 0.13 } }
	local y = 0.05
	for _, f in filas do
		local t = Instance.new("TextLabel")
		t.BackgroundTransparency, t.TextScaled, t.Text = 1, true, f[1]
		t.FontFace, t.TextColor3 = Font.fromEnum(f[2]), f[3]
		t.Position, t.Size = UDim2.fromScale(0.05, y), UDim2.fromScale(0.9, f[4] - 0.03)
		t.Parent = g
		y += f[4] + 0.01
	end
	g.Parent = ayuda
end

-- ───────── Arenas
local function portal(id: string, d: Vector3)
	local j = Juegos[id]
	local base = d * PORTAL + V(0, Y, 0)
	local cf = CFrame.lookAt(base, V(0, Y, 0))
	letrero(d * ARCO + V(0, Y, 0), V(0, Y, 0), j.titulo, j.color2:Lerp(Color3.new(1, 1, 1), 0.35), 1.15)
	Kit.malla("tarima", cf * CFrame.new(0, 0.8, 0), 1.1, { CastShadow = true, Parent = plaza })
	for _, q in { { 1, 11 }, { 1.85, 9.4 } } do
		Kit.pieza({ Name = "Solido", Size = V(q[1], q[2] * 2, q[2] * 2), CFrame = CFrame.new(base + V(0, q[1] / 2 + 0.8, 0)) * acostado, Shape = Enum.PartType.Cylinder, Transparency = 1, Parent = plaza })
	end
	local c = cf * CFrame.new(0, 10.6, 4.5)
	Kit.malla("anillo", c * CFrame.Angles(math.rad(90), 0, 0), 2, { Color = j.color, Material = M.Neon, Parent = plaza })
	Kit.malla("anillo", c * CFrame.Angles(math.rad(90), 0, 0), V(2.25, 1.4, 2.25), { Color = C(250, 246, 255), Parent = plaza })
	for k = 1, 2 do
		local v = Kit.humo({ Name = "Vortice", Size = V(16.4, 16.4, 0.05), CFrame = c * CFrame.new(0, 0, (k - 1.5) * 0.3), Transparency = 1, Parent = plaza })
		v:SetAttribute("giro", if k == 1 then 70 else -45)
		for _, cara in { Enum.NormalId.Front, Enum.NormalId.Back } do
			local g = Instance.new("SurfaceGui")
			g.Face, g.LightInfluence, g.Brightness = cara, 0, 1.6
			g.CanvasSize = Vector2.new(256, 256)
			local im = Instance.new("ImageLabel")
			im.Size, im.BackgroundTransparency = UDim2.fromScale(1, 1), 1
			im.Image, im.ImageColor3 = if k == 1 then Kit.tex.vortice else Kit.tex.brillo, if k == 1 then j.color2 else j.color
			im.ImageTransparency = if k == 1 then 0.05 else 0.25
			im.Parent = g
			g.Parent = v
		end
	end
	local zona = Kit.humo({ Name = id, Size = V(1, 1, 1), CFrame = CFrame.new(base + V(0, 3, 0)), Transparency = 1, Parent = portales })
	local at = Instance.new("Attachment")
	at.WorldCFrame = c
	at.Parent = zona
	at.WorldCFrame = c
	Kit.emisor(at, { tex = "destello", color = { j.color2, j.color }, tam = { 0, 1.3, 0 }, vida = { 1, 1.8 }, vel = { 3, 9 }, abre = 180, rate = 14, luz = 1, giro = 90 })
	local l = Instance.new("PointLight")
	l.Color, l.Range, l.Brightness = j.color, 34, 2
	l.Parent = zona
	return cf
end

-- Torre: una torre de verdad que se ve desde toda la plaza.
do
	local d = ARENAS.torre
	portal("torre", d)
	local b = d * FONDO
	for k = 0, 2 do
		Kit.malla("pilar", CFrame.new(b.X, Y - 2 + k * 26, b.Z) * CFrame.Angles(0, k * 1.3, 0), 0.68, { Color = ({ C(240, 206, 140), C(128, 190, 110), C(190, 226, 255) })[k + 1], CastShadow = true, Parent = plaza })
	end
	solido(V(b.X, Y, b.Z), V(15, 78, 15))
	Kit.malla("cristales", CFrame.new(b.X, Y + 76, b.Z), 2.2, { Color = C(150, 110, 255), Material = M.Neon, Parent = plaza })
	for k = 0, 21 do
		local a = k * 0.62 + 1.9
		local n = ({ "losaPlaya", "losaSelva", "losaVolcan", "losaHielo", "losaEspacio" })[math.floor(k / 4.5) + 1]
		Kit.malla(n, CFrame.new(b.X + math.cos(a) * 15, Y + 1.5 + k * 3.3, b.Z + math.sin(a) * 15) * CFrame.Angles(0, -a, 0), V(0.75, 1, 0.75), { CanCollide = true, CastShadow = true, Parent = plaza })
	end
	for _, q in { { -26, -104, 20, 1 }, { 27, -108, 200, 1.1 }, { -31, -130, 80, 0.9 }, { 31, -136, 300, 1 } } do
		pon("palmera", q[1], q[2], q[3], q[4], 1, 2)
	end
	for _, q in { { -20, -118, 1, C(120, 220, 255) }, { 20, -120, 0.9, C(200, 130, 255) } } do
		pon("cristales", q[1], q[2], 30, q[3], 1, 3, { Color = q[4] })
	end
end
-- Rey: castillo, banderas y la corona gigante sobre la montaña.
do
	local d = ARENAS.rey
	local cf = portal("rey", d)
	for _, x in { -21, 21 } do
		local q = (cf * CFrame.new(x, 0, 6)).Position
		Kit.malla("torreon", CFrame.new(q.X, Y - 0.2, q.Z) * CFrame.Angles(0, x, 0), 1.15, { CastShadow = true, Parent = plaza })
		Kit.malla("techo", CFrame.new(q.X, Y + 21, q.Z), 1.1, { Color = C(224, 62, 82), CastShadow = true, Parent = plaza })
		solido(q, V(8, 20, 8))
		local e = (cf * CFrame.new(x * 0.62, 0, -8)).Position
		pon("antorcha", e.X, e.Z, 0, 1.1, 1, 1.4):SetAttribute("fuego", true)
		local w = (cf * CFrame.new(x * 1.25, 0, -14)).Position
		pon("bandera", w.X, w.Z, 60 + x * 3, 1.15, 1, 1, { Color = C(255, 196, 60) })
		local s = (cf * CFrame.new(x * 0.95, 0, -20)).Position
		Kit.malla("casco", CFrame.new(s.X, Y + 1.5, s.Z) * cf.Rotation, 1, { CastShadow = true, Parent = plaza })
		Kit.malla("barril", CFrame.new(s.X, Y - 1.6, s.Z), 1, { CastShadow = true, Parent = plaza })
	end
	local f = d * (FONDO + 6)
	Kit.malla("corona", CFrame.new(f.X, Y + 40, f.Z), 2.6, { Name = "Corona", Parent = plaza })
end
-- Isla: volcán humeante, casa torcida, tornado y restos.
do
	local d = ARENAS.isla
	local cf = portal("isla", d)
	local f = d * (FONDO + 8)
	local v = Kit.malla("volcan", CFrame.new(f.X, Y - 2, f.Z), 1.75, { Name = "Volcan", CastShadow = true, Parent = plaza })
	local at = Instance.new("Attachment")
	at.Position = V(0, v.Size.Y / 2 - 2, 0)
	at.Parent = v
	Kit.emisor(at, { tex = "humo", color = { C(255, 150, 60), C(90, 80, 95), C(60, 55, 66) }, tam = { 3, 9, 15 }, transp = { 0.1, 0.3, 1 }, vida = { 4, 6 }, vel = { 8, 12 }, abre = 12, rate = 6, giro = 25 })
	Kit.emisor(at, { tex = "brillo", color = { C(255, 220, 90), C(255, 90, 30) }, tam = { 1, 0 }, vida = { 1, 2 }, vel = { 14, 26 }, abre = 35, acel = V(0, -22, 0), rate = 12, luz = 1 })
	local h = (cf * CFrame.new(-24, 0, 0)).Position
	Kit.malla("casa", CFrame.new(h.X, Y - 1.2, h.Z) * cf.Rotation * CFrame.Angles(0, -0.7, 0.16), 1, { CastShadow = true, Parent = plaza })
	solido(h, V(9, 10, 9))
	local w = (cf * CFrame.new(25, 0, 2)).Position
	local tor = Instance.new("Model")
	tor.Name = "Tornado"
	for k = 1, 7 do
		Kit.malla("anillo", CFrame.new(w.X, Y + k * 2.3, w.Z), 0.22 + k * 0.13, { Name = tostring(k), Color = C(214, 220, 238), Transparency = 0.3, Parent = tor })
	end
	tor.Parent = plaza
	for _, q in { { -13, -16, 40, 1 }, { 15, -18, 150, 1.05 }, { 29, 14, 260, 0.95 } } do
		local s = (cf * CFrame.new(q[1] * 1.6, 0, q[2])).Position
		pon("palmera", s.X, s.Z, q[3], q[4], 1, 2)
	end
	for i, q in { { -12, -12 }, { -15, -9 }, { 13, -11 } } do
		local s = (cf * CFrame.new(q[1], 0, q[2])).Position
		Kit.malla("barril", CFrame.new(s.X, Y + (if i == 2 then 1.4 else -0.1), s.Z) * (if i == 2 then CFrame.Angles(math.rad(90), 0, 1) else CFrame.new()), 1, { CastShadow = true, Parent = plaza })
	end
	local s = (cf * CFrame.new(-16, 0, -20)).Position
	pon("rocas", s.X, s.Z, 30, 0.8, 1)
end

-- Coloca un modelo respecto al portal: x a los lados, z hacia el fondo.
local function ponEn(cf: CFrame, n: string, x: number, y: number, z: number, giro: number, esc: any, props: any?): MeshPart
	props = props or {}
	props.Parent = plaza
	if props.CastShadow == nil then
		props.CastShadow = true
	end
	return Kit.malla(n, cf * CFrame.new(x, y, z) * CFrame.Angles(0, math.rad(giro), 0), esc, props)
end
local function choque(cf: CFrame, x: number, z: number, tam: Vector3)
	Kit.pieza({ Name = "Solido", Size = tam, CFrame = cf * CFrame.new(x, tam.Y / 2, z), Transparency = 1, CastShadow = false, Parent = plaza })
end
-- Autopista: tramo de carretera con atasco y edificios.
do
	local cf = portal("autopista", ARENAS.autopista)
	Kit.malla("portico", cf * CFrame.new(0, -0.4, 22), V(0.62, 0.95, 0.8), { CastShadow = true, Parent = plaza })
	ponEn(cf, "edificioA", -30, -3, 44, 0, 0.75, { Color = C(255, 214, 196) })
	ponEn(cf, "edificioC", 0, -3, 50, 0, 0.7, { Color = C(200, 224, 255) })
	ponEn(cf, "edificioB", 30, -3, 44, 0, 0.62, { Color = C(255, 240, 200) })
	for _, q in { { "deportivo", -21, 4, 200, C(255, 92, 92) }, { "taxi", 21, 2, 165, Color3.new(1, 1, 1) }, { "camion", -23, -17, 185, C(76, 158, 255) }, { "coche", 22, -16, 172, C(120, 220, 140) } } do
		ponEn(cf, q[1], q[2], 0, q[3], q[4], 0.95, { Color = q[5] })
		choque(cf, q[2], q[3], if q[1] == "camion" then V(9, 11, 26) else V(7, 5, 14))
	end
	for _, x in { -13, -10, 10, 13 } do
		ponEn(cf, "cono", x, 0, -12, 0, 0.8)
	end
end
-- Rieles: locomotora parada en su vía, andén y señales.
do
	local cf = portal("rieles", ARENAS.rieles)
	for k = -1, 2 do
		for _, x in { -21, 21 } do
			ponEn(cf, "via", x, 0.7, k * 20 - 8, 0, 1, { CastShadow = false })
		end
	end
	ponEn(cf, "locomotora", -21, 1.8, 0, 0, 1, { Color = C(46, 196, 140) })
	ponEn(cf, "vagon", -21, 1.8, 30, 0, 1, { Color = C(255, 206, 80) })
	ponEn(cf, "vagonCarga", 21, 1.8, 14, 0, 1, { Color = C(255, 110, 100) })
	choque(cf, -21, 0, V(10, 13, 31))
	choque(cf, 21, 14, V(10, 12, 28))
	ponEn(cf, "estacion", 0, -0.4, 40, 90, 1)
	ponEn(cf, "senalTren", 12, 0, -14, 180, 1)
	ponEn(cf, "barreraTren", -21, 0.2, -24, 0, 1)
	ponEn(cf, "portonTren", 21, 0.2, -18, 180, 0.9)
end
-- Carrera al Cielo: islas flotando, molino y arcoíris.
do
	local cf = portal("cielo", ARENAS.cielo)
	ponEn(cf, "arcoiris", 0, -3, 36, 0, 1.25, { CastShadow = false })
	for k, q in { { -20, 7, 10, 0.55 }, { -28, 16, 24, 0.7 }, { -12, 25, 38, 0.6 }, { 9, 33, 42, 0.75 }, { 27, 41, 30, 0.9 } } do
		ponEn(cf, "islote", q[1], q[2], q[3], k * 40, q[4])
		if k % 2 == 1 then
			ponEn(cf, "cerezo", q[1], q[2] - 0.3, q[3], k * 60, 0.6)
		end
	end
	ponEn(cf, "molino", 27, 40.6, 30, 180, 0.7)
	ponEn(cf, "globoAire", 25, 6, 8, 20, 0.8, { Color = C(255, 130, 160) })
	for _, q in { { -17, -10, 0.8 }, { 17, -12, 0.7 }, { 14, 16, 1 } } do
		ponEn(cf, "nubePiso", q[1], 0.4, q[2], q[1] * 9, q[3])
	end
end
-- Parkour: azoteas escalonadas y una grúa.
do
	local cf = portal("parkour", ARENAS.parkour)
	for _, q in { { -22, 12, -46, C(255, 214, 196) }, { -4, 34, -36, C(200, 224, 255) }, { 20, 26, -24, C(232, 214, 255) } } do
		ponEn(cf, "azotea", q[1], 60 + q[3], q[2], 0, 0.92, { Color = q[4] })
		choque(cf, q[1], q[2], V(18, 60 + q[3], 18))
	end
	ponEn(cf, "tanqueAgua", -24, 14, 14, 0, 0.6)
	ponEn(cf, "antena", 20, 36, 26, 0, 0.7)
	ponEn(cf, "aire", -4, 24, 34, 0, 1)
	ponEn(cf, "grua", 32, -1, 6, 200, 0.85)
	ponEn(cf, "andamio", 19, 8.6, -8, 0, 1)
	ponEn(cf, "andamio", -18, 8.6, -12, 0, 1)
end
-- Bola Loca: una bola de cristal gigante entre dulces.
do
	local cf = portal("bola", ARENAS.bola)
	local b = Kit.humo({ Shape = Enum.PartType.Ball, Size = V(34, 34, 34), CFrame = cf * CFrame.new(0, 17, 40), Color = C(170, 226, 255), Material = M.Glass, Transparency = 0.55, Parent = plaza })
	for i = 0, 1 do
		Kit.malla("anillo", b.CFrame * CFrame.Angles(0.4, 0, i * math.pi / 2), V(3.75, 2, 3.75), { Color = if i == 0 then C(255, 110, 165) else C(255, 206, 80), Parent = plaza })
	end
	for _, q in { { "paleta", -23, 6, 1 }, { "paleta", 27, 22, 1.25 }, { "baston", 22, 4, 1 }, { "baston", -27, 24, 1.3 } } do
		ponEn(cf, q[1], q[2], -0.3, q[3], q[2] * 5, q[4])
		choque(cf, q[2], q[3], V(2, 14, 2))
	end
	ponEn(cf, "dona", -19, 1, -13, 20, 0.7)
	ponEn(cf, "mina", 19, 3.4, -13, 20, 0.7)
	ponEn(cf, "cubo", -24, 0, -26, 30, 0.8, { Color = C(110, 196, 255) })
end
-- Dominó: media luna de fichas de colores alrededor del portal.
do
	local cf = portal("domino", ARENAS.domino)
	for k = 0, 14 do
		local a = math.rad(-20 + k * 220 / 14)
		local x, z = math.cos(a) * 21, 6 + math.sin(a) * 21
		ponEn(cf, "ficha" .. (k % 3 + 1), x, 0, z, -math.deg(a), 1.35, { Color = Color3.fromHSV(k / 15, 0.6, 1) })
	end
	ponEn(cf, "libro", -26, -0.3, 40, 25, 1, { Color = C(236, 92, 104) })
	ponEn(cf, "taza", -26, 5.6, 40, 200, 0.85)
	ponEn(cf, "lapiz", 26, -1, 40, 0, 0.95)
	ponEn(cf, "cubo", 8, -0.3, 44, 10, 1.3, { Color = C(110, 206, 140) })
	ponEn(cf, "cubo", 8, 10, 44, 40, 1.1, { Color = C(255, 206, 80) })
	ponEn(cf, "trofeo", -5, -0.3, 40, 180, 0.8)
end
-- ───────── Naturaleza y luces
local azar = Random.new(77)
local caminos = { SUR }
for _, d in ARENAS do
	table.insert(caminos, d)
end
for _, d in caminos do
	local lado = V(-d.Z, 0, d.X)
	for _, k in { 48, 96 } do
		if d ~= SUR or k == 48 then
			for _, s in { -1, 1 } do
				local p = d * (if d == SUR then 54 else k) + lado * 10.5 * s
				local f = pon("farol", p.X, p.Z, 0, 1, 1, 1.6)
				f:SetAttribute("farol", true)
			end
		end
	end
end
local puestos = {}
local function libre(x: number, z: number, sep: number): boolean
	local r = math.sqrt(x * x + z * z)
	if r < 48 or r > 186 or camino(x, z) < 15 or arena(x, z) < 40 or altura(x, z) < 5 then
		return false
	end
	for _, d in ARENAS do
		if lejos(x, z, d, FONDO + 6) < 36 then
			return false
		end
	end
	if (x + 19) ^ 2 + (z - 56) ^ 2 < 300 then
		return false
	end
	for _, q in puestos do
		if (q.X - x) ^ 2 + (q.Z - z) ^ 2 < sep * sep then
			return false
		end
	end
	return true
end
local function sembrar(n: number, sep: number, f: (number, number, number) -> ())
	local hechos, intentos = 0, 0
	while hechos < n and intentos < n * 60 do
		intentos += 1
		local x, z = azar:NextNumber(-190, 190), azar:NextNumber(-190, 190)
		if libre(x, z, sep) then
			hechos += 1
			table.insert(puestos, V(x, 0, z))
			f(x, z, hechos)
		end
	end
end
sembrar(46, 13, function(x, z, i)
	local h = altura(x, z)
	local n = if h > Y + 8 then "pino" elseif i % 5 == 0 then "cerezo" elseif i % 4 == 0 then "pino" else "arbol"
	pon(n, x, z, azar:NextInteger(0, 360), azar:NextNumber(0.85, 1.35), if i % 3 == 0 then 2 else 1, 2.4)
end)
sembrar(26, 7, function(x, z, i)
	pon(if i % 3 == 0 then "rocas" else "arbusto", x, z, azar:NextInteger(0, 360), azar:NextNumber(0.7, 1.2), 2)
end)
sembrar(44, 5, function(x, z, i)
	pon(if i % 9 == 0 then "hongo" else "flores", x, z, azar:NextInteger(0, 360), if i % 9 == 0 then azar:NextNumber(0.3, 0.7) else azar:NextNumber(0.9, 1.5), 3, nil, { CastShadow = false })
end)
-- Nubes lejanas
for i = 1, 12 do
	local a = i / 12 * math.pi * 2
	local n = Kit.malla("nube", CFrame.new(math.cos(a) * azar:NextNumber(230, 360), azar:NextNumber(95, 150), math.sin(a) * azar:NextNumber(230, 360)) * CFrame.Angles(0, a, 0), azar:NextNumber(3, 6), { Name = "Nube", Parent = adornos })
	n:SetAttribute("nivel", 2)
end

plaza.Parent = Workspace
