--!nonstrict
-- «Isla de Desastres»: un pueblito, un volcán y un cerro. Sobrevive a los desastres que llegan solos y a los de tu público.
local Fx = require(script.Parent:WaitForChild("Fx"))
local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Aguante = require(script.Parent:WaitForChild("Aguante"))
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material

local Isla = setmetatable({}, { __index = Aguante })
Isla.__index = Isla
Isla.nombre = "isla"
Isla.TOTAL = 180
Isla.PENA = 15
Isla.AGUA = -1
Isla.META = "¡SOBREVIVISTE!"
Isla.ORIGEN = V(-3000, 0, 0)
Isla.nivelMar = 0
local O = Isla.ORIGEN
local VOL = V(-66, 0, -62)
local CERRO = V(64, 0, 54)

local function lejos(x: number, z: number, p: Vector3): number
	return math.sqrt((x - p.X) ^ 2 + (z - p.Z) ^ 2)
end
local function calle(x: number, z: number): number
	-- Calle en cruz con una curva suave.
	return math.min(math.abs(z - math.sin(x / 28) * 7) + math.max(0, math.abs(x) - 88), math.abs(x - 6) + math.max(0, math.abs(z) - 84))
end
local function altura(x: number, z: number): number
	local r = math.sqrt(x * x + z * z)
	local a = math.atan2(z, x)
	local costa = 128 + math.noise(math.cos(a) * 2.4, math.sin(a) * 2.4, 4) * 30
	local t = math.clamp((r - costa + 22) / 44, 0, 1)
	local h = 8 - t * t * (3 - 2 * t) * 26
	h = math.max(h, 7 + 34 * (1 - lejos(x, z, VOL) / 36))
	-- Cerro con la cima plana: refugio del tsunami.
	h = math.max(h, 8 + math.min(27, 46 * (1 - lejos(x, z, CERRO) / 44)))
	return h
end

function Isla.nuevo(ctx: any)
	return Aguante.crear(Isla, ctx)
end

function Isla:construir()
	Fx.cielo(C(200, 226, 255), 13.5, 1.3)
	Kit.terreno({
		centro = O, radio = 192, y0 = -20, y1 = 48, agua = 0, pausa = true, altura = altura,
		material = function(x, z, h)
			if lejos(x, z, VOL) < 36 and h > 9 then
				return M.Basalt
			elseif h < 6 then
				return M.Sand
			elseif lejos(x, z, CERRO) < 43 and h > 10 then
				return if h > 33 then M.LeafyGrass else M.Grass
			elseif calle(x, z) < 5 then
				return M.Pavement
			end
			return if math.noise(x / 20, z / 20) > 0.15 then M.LeafyGrass else M.Grass
		end,
	})
	Kit.mar(O, 2048, 0, 384)
	local f = self.carpeta
	local function pon(nombre: string, x: number, z: number, giro: number, e: any, nivel: number, col: Vector3?, props: any?)
		props = props or {}
		props.Parent = f
		props.CastShadow = true
		local h = altura(x, z)
		local p = Kit.malla(nombre, CFrame.new(O.X + x, h - 0.2, O.Z + z) * CFrame.Angles(0, math.rad(giro), 0), e, props)
		if col then
			Kit.pieza({ Size = col, CFrame = CFrame.new(O.X + x, h + col.Y / 2, O.Z + z) * CFrame.Angles(0, math.rad(giro), 0), Transparency = 1, CastShadow = false, Parent = f })
		end
		if nivel > 1 then
			Calidad.adorno(p, nivel)
		end
		return p
	end
	-- Volcán de la isla
	local v = Kit.malla("volcan", CFrame.new(O.X + VOL.X, 4, O.Z + VOL.Z), V(2.35, 2.5, 2.35), { CastShadow = true, Parent = f })
	self.volcan = v.Position + V(0, v.Size.Y / 2, 0)
	local at = Instance.new("Attachment")
	at.Position = V(0, v.Size.Y / 2 - 2, 0)
	at.Parent = v
	Kit.emisor(at, { tex = "humo", color = { C(255, 150, 70), C(110, 100, 116) }, tam = { 4, 13 }, transp = { 0.3, 0.5, 1 }, vida = { 3, 5 }, vel = { 9, 14 }, abre = 12, rate = 5, giro = 25 })
	-- Casas a los lados de la calle
	for _, q in { { -44, 20, 180 }, { -14, 24, 180 }, { 32, 26, 200 }, { -30, -22, 0 }, { 28, -22, 10 }, { 60, -18, 0 }, { 26, -60, -90 }, { -18, 62, 90 } } do
		pon("casa", q[1], q[2], q[3] + 180, 1.15, 1, V(10.4, 8.6, 9.4))
	end
	for _, q in { { -64, 9 }, { -26, 6 }, { 18, 8 }, { 46, 7 }, { 13, -40 }, { 13, 44 }, { -1, -72 } } do
		pon("farol", q[1], q[2], 0, 1, 1, V(1, 12, 1))
	end
	for _, q in { { -8, 12, 0 }, { 20, -12, 180 }, { 14, 60, 90 } } do
		pon("banco", q[1], q[2], q[3], 1, 1, V(6, 2.2, 2.4))
	end
	-- Mirador en el cerro
	pon("torreon", CERRO.X + 7, CERRO.Z + 6, 0, 0.85, 1, V(7, 15, 7), { Color = C(255, 236, 226) })
	Kit.malla("techo", CFrame.new(O.X + CERRO.X + 7, altura(CERRO.X, CERRO.Z) + 14.8, O.Z + CERRO.Z + 6), 0.85, { Color = C(230, 70, 80), CastShadow = true, Parent = f })
	pon("bandera", CERRO.X - 8, CERRO.Z - 2, 30, 1, 1, nil, { Color = C(255, 90, 100) })
	local azar = Random.new(12)
	local puestos = {}
	for i = 1, 260 do
		if #puestos > 74 then
			break
		end
		local x, z = azar:NextNumber(-134, 134), azar:NextNumber(-134, 134)
		local h = altura(x, z)
		local bien = h > 3 and calle(x, z) > 11 and lejos(x, z, VOL) > 42 and lejos(x, z, CERRO) > 20
		for _, p in puestos do
			bien = bien and lejos(x, z, p) > 9
		end
		for _, q in { { -44, 20 }, { -14, 24 }, { 32, 26 }, { -30, -22 }, { 28, -22 }, { 60, -18 }, { 26, -60 }, { -18, 62 } } do
			bien = bien and lejos(x, z, V(q[1], 0, q[2])) > 14
		end
		if bien then
			table.insert(puestos, V(x, 0, z))
			local n = if h < 7 then "palmera" elseif i % 4 == 0 then "arbol" elseif i % 4 == 1 then "arbusto" elseif i % 4 == 2 then "flores" else "palmera"
			local chico = n == "flores" or n == "arbusto"
			pon(n, x, z, i * 47, azar:NextNumber(0.8, 1.2), if chico then 3 elseif i % 2 == 0 then 1 else 2, if chico then nil else V(2, 10, 2))
		end
	end
	for i = 1, 8 do
		local a = i / 8 * math.pi * 2
		Calidad.adorno(Kit.malla("nube", CFrame.new(O + V(math.cos(a) * 210, 80 + (i % 3) * 20, math.sin(a) * 210)) * CFrame.Angles(0, -a, 0), 3 + i % 3, { Parent = f }), 2)
	end
	self.sig, self.ultimo = 10, ""
end

function Isla:salida(): CFrame
	local p = O + V(6, altura(6, 0) + 4, 0)
	return CFrame.lookAt(p, V(O.X + CERRO.X, p.Y, O.Z + CERRO.Z))
end
function Isla:destino(sube: boolean, cual: string): Vector3
	local r = Fx.raiz()
	if sube and r then
		-- Te levanta y te deja donde estabas (o en la calle si estabas en el aire).
		local s, hay = Fx.suelo(r.Position, 6, 60)
		return if hay and s.Y > 2 then s + V(0, 3.4, 0) else self:salida().Position
	elseif cual == "inicio" then
		return self:salida().Position
	end
	local a = math.random() * math.pi * 2
	local x, z = math.cos(a) * 84, math.sin(a) * 84
	return O + V(x, altura(x, z) + 5, z)
end
function Isla:cuenta(): boolean
	return true
end

-- Desastres que llegan solos, cada vez más seguidos.
local LISTA = { { "tornado", 9, "🌪 ¡Se acerca un tornado!" }, { "tsunami", 1, "🌊 ¡TSUNAMI! Sube al cerro" }, { "volcan", 8, "🌋 ¡El volcán despierta!" }, { "tormenta", 7, "⛈ Tormenta eléctrica" }, { "meteoritos", 8, "☄ ¡Lluvia de meteoritos!" }, { "ventisca", 9, "❄ Llega una ventisca" }, { "temblor", 6, "🏚 ¡Terremoto!" } }
function Isla:tic(dt: number)
	self.sig -= dt
	if self.sig <= 3 and not self.elegido then
		local d
		repeat
			d = LISTA[math.random(#LISTA)]
		until d[1] ~= self.ultimo
		self.elegido, self.ultimo = d, d[1]
		self.ctx.aviso(d[3])
		Fx.sonido("alarma", 2)
	end
	if self.sig <= 0 then
		local d = self.elegido
		self.elegido = nil
		self.sig = 19 - self.paso / self.TOTAL * 7
		self.ctx.propio({ a = d[1], n = d[2], s = "", by = "" })
	end
end

return Isla
