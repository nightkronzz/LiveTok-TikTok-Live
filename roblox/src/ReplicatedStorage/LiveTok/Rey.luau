--!nonstrict
-- «Rey de la Montaña»: quédate en la cima junto al trono hasta juntar los segundos. Bajan rocas y suben rivales.
local Debris = game:GetService("Debris")
local Players = game:GetService("Players")

local Fx = require(script.Parent:WaitForChild("Fx"))
local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Rivales = require(script.Parent:WaitForChild("Rivales"))
local Aguante = require(script.Parent:WaitForChild("Aguante"))
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material

local Rey = setmetatable({}, { __index = Aguante })
Rey.__index = Rey
Rey.nombre = "rey"
Rey.TOTAL = 120
Rey.PENA = 10
Rey.AGUA = -1
Rey.META = "¡ERES EL REY!"
Rey.ORIGEN = V(3000, 0, 0)
local O = Rey.ORIGEN
local CIMA, RCIMA, RBASE = 84, 23, 118

local function altura(x: number, z: number): number
	local r = math.sqrt(x * x + z * z)
	if r < RCIMA then
		return CIMA
	end
	local a = math.atan2(z, x)
	local costa = 146 + math.noise(math.cos(a) * 2, math.sin(a) * 2, 9) * 18
	if r > RBASE then
		local t = math.clamp((r - costa + 14) / 40, 0, 1)
		return 8 - t * t * (3 - 2 * t) * 26
	end
	local u = 1 - (r - RCIMA) / (RBASE - RCIMA) -- 1 arriba, 0 abajo
	-- Cuatro caminos en rampa; entre ellos, terrazas.
	local camino = math.abs(((a / (math.pi / 2)) % 1) - 0.5) * 2 -- 0 = centro del camino
	local w = math.clamp((camino * r * 0.78 - 7) / 8, 0, 1)
	local rampa = u ^ 1.12
	local t = u * 5 + math.noise(x / 26, z / 26, 2) * 0.35
	local f = t - math.floor(t)
	local terraza = math.clamp((math.floor(t) + math.clamp((f - 0.45) / 0.55, 0, 1) ^ 1.5) / 5, 0, 1)
	return 8 + (CIMA - 8) * (rampa + (terraza - rampa) * w)
end

function Rey.nuevo(ctx: any)
	return Aguante.crear(Rey, ctx)
end

function Rey:construir()
	Fx.cielo(C(214, 226, 255), 15.2, 1.4)
	Kit.terreno({
		centro = O, radio = 192, y0 = -20, y1 = 100, agua = 0, pausa = true, altura = altura,
		material = function(x, z, h, y)
			local r = math.sqrt(x * x + z * z)
			local a = math.atan2(z, x)
			local camino = math.abs(((a / (math.pi / 2)) % 1) - 0.5) * 2 * r * 0.78
			if r < RCIMA - 2 then
				return M.Pavement
			elseif h < 5.5 then
				return M.Sand
			elseif camino < 7 and r < RBASE + 14 then
				return M.Cobblestone
			elseif h > 62 then
				return M.Snow
			end
			local pend = math.abs(altura(x + 3, z) - h) + math.abs(altura(x, z + 3) - h)
			return if pend > 5 then M.Rock else M.Grass
		end,
	})
	Kit.mar(O, 2048, 0, 384)
	local f = self.carpeta
	local function pon(nombre: string, x: number, z: number, giro: number, e: any, nivel: number, props: any?, sube: number?)
		props = props or {}
		props.Parent = f
		props.CastShadow = true
		local p = Kit.malla(nombre, CFrame.new(O.X + x, altura(x, z) - 0.3 + (sube or 0), O.Z + z) * CFrame.Angles(0, giro, 0), e, props)
		if nivel > 1 then
			Calidad.adorno(p, nivel)
		end
		return p
	end
	-- Cima: trono, corona, banderas y antorchas.
	Kit.pieza({ Shape = Enum.PartType.Cylinder, Size = V(1, 26, 26), CFrame = CFrame.new(O + V(0, CIMA + 0.1, 0)) * CFrame.Angles(0, 0, math.pi / 2), Color = C(255, 226, 150), Parent = f })
	Kit.pieza({ Shape = Enum.PartType.Cylinder, Size = V(1, 23, 23), CFrame = CFrame.new(O + V(0, CIMA + 0.2, 0)) * CFrame.Angles(0, 0, math.pi / 2), Color = C(196, 60, 90), Parent = f })
	self.aro = Fx.pieza({ Size = V(RCIMA * 2, 0.05, RCIMA * 2), Position = O + V(0, CIMA + 0.9, 0), Transparency = 1, Parent = f })
	local d = Instance.new("Decal")
	d.Texture, d.Face, d.Color3 = Kit.tex.sello, Enum.NormalId.Top, C(255, 220, 110)
	d.Parent = self.aro
	Kit.malla("trono", CFrame.new(O + V(0, CIMA + 0.6, 9)), 1, { CastShadow = true, Parent = f })
	Kit.pieza({ Size = V(7, 9, 5), Position = O + V(0, CIMA + 4, 10), Transparency = 1, CastShadow = false, Parent = f })
	self.corona = Kit.malla("corona", CFrame.new(O + V(0, CIMA + 20, 0)), 1.7, { Parent = f })
	Kit.emisor(self.corona, { tex = "destello", color = { Color3.new(1, 1, 1), C(255, 220, 90) }, tam = { 0, 1.6, 0 }, vida = { 0.8, 1.6 }, vel = 4, abre = 180, rate = 10, luz = 1 })
	for i = 0, 3 do
		local a = i * math.pi / 2
		pon("bandera", math.cos(a) * 20, math.sin(a) * 20, a, 1, 1, { Color = if i % 2 == 0 then C(255, 200, 60) else C(230, 60, 90) })
		local b = a + math.pi / 4
		for _, s in { -1, 1 } do
			local x, z = math.cos(b) * 24 - math.sin(b) * 8 * s, math.sin(b) * 24 + math.cos(b) * 8 * s
			local p = pon("antorcha", x, z, 0, 1, 1)
			Kit.emisor(p, { tex = "llama", tam = { 1.6, 0.3 }, vida = { 0.3, 0.6 }, vel = { 3, 6 }, abre = 10, rate = 14, luz = 0.8, rot = 0 }).Name = "Fuego"
		end
		-- Puertas del castillo al pie de cada camino.
		for _, s in { -1, 1 } do
			local x, z = math.cos(b) * 124 - math.sin(b) * 15 * s, math.sin(b) * 124 + math.cos(b) * 15 * s
			pon("torreon", x, z, b, 0.95, 1)
			pon("techo", x, z, 0, 0.92, 1, { Color = if i % 2 == 0 then C(226, 66, 86) else C(86, 110, 220) }, 17)
			Kit.pieza({ Size = V(7, 18, 7), Position = O + V(x, 17, z), Transparency = 1, CastShadow = false, Parent = f })
		end
	end
	local azar = Random.new(5)
	for i = 1, 70 do
		local a, r = azar:NextNumber(0, math.pi * 2), azar:NextNumber(34, 138)
		local x, z = math.cos(a) * r, math.sin(a) * r
		local camino = math.abs(((a / (math.pi / 2)) % 1) - 0.5) * 2 * r * 0.78
		local h = altura(x, z)
		local pend = math.abs(altura(x + 3, z) - h) + math.abs(altura(x, z + 3) - h)
		if camino > 13 and h > 6 and pend < 4.5 then
			local n = if h > 58 then "pinoNieve" elseif i % 5 == 0 then "rocas" elseif i % 7 == 0 then "cristales" else "pino"
			pon(n, x, z, a * 5, azar:NextNumber(0.6, 1.05), if i % 3 == 0 then 1 elseif i % 3 == 1 then 2 else 3, if n == "cristales" then { Color = C(140, 200, 255) } else nil)
		end
	end
	for i = 1, 9 do
		local a = i / 9 * math.pi * 2
		local n = Kit.malla("nube", CFrame.new(O + V(math.cos(a) * 190, 70 + (i % 3) * 22, math.sin(a) * 190)) * CFrame.Angles(0, -a, 0), 3 + i % 3, { Parent = f })
		Calidad.adorno(n, 2)
	end
	self.sigRoca, self.sigRival, self.arriba = 6, 12, false
end

function Rey:salida(): CFrame
	local x, z = math.cos(math.pi / 4) * 112, math.sin(math.pi / 4) * 112
	local p = O + V(x, altura(x, z) + 4, z)
	return CFrame.lookAt(p, V(O.X, p.Y, O.Z))
end
function Rey:destino(sube: boolean, cual: string): Vector3
	if sube then
		return O + V(math.random(-8, 8), CIMA + 4, math.random(-10, 2))
	elseif cual == "inicio" then
		return self:salida().Position
	end
	local r = Fx.raiz()
	local d = r and (r.Position - O) * V(1, 0, 1)
	d = if d and d.Magnitude > 3 then d.Unit else V(1, 0, 0)
	d = CFrame.Angles(0, math.random() - 0.5, 0) * d
	local k = math.min(112, math.max(48, (r and ((r.Position - O) * V(1, 0, 1)).Magnitude or 0) + 34))
	return O + V(d.X * k, altura(d.X * k, d.Z * k) + 4, d.Z * k)
end
function Rey:cuenta(r: BasePart): boolean
	local d = r.Position - O
	local arriba = (d * V(1, 0, 1)).Magnitude < RCIMA + 1 and d.Y > CIMA - 1 and d.Y < CIMA + 40
	if arriba ~= self.arriba then
		self.arriba = arriba
		self.ctx.estado(if arriba then "👑 ¡Estás en la cima!" else "⛰ Sube a la cima para sumar")
	end
	return arriba
end

function Rey:roca(r: BasePart)
	local d = (r.Position - O) * V(1, 0, 1)
	d = if d.Magnitude > 4 then d.Unit else V(1, 0, 0)
	local e = 6 + math.random() * 3
	-- Si estás arriba, llega volando desde fuera; si estás subiendo, rueda desde la cima.
	local desde = if self.arriba then r.Position + CFrame.Angles(0, math.random() * 6, 0) * V(60, 46, 0) else O + d * (RCIMA + 6) + V(0, CIMA + 10, 0)
	local b = Fx.pieza({ Shape = Enum.PartType.Ball, Size = Vector3.one * e, Position = desde, Material = M.Slate, Color = C(118, 110, 130) })
	b.CastShadow, b.CanCollide, b.CanTouch, b.Anchored = true, true, true, false
	b.CustomPhysicalProperties = PhysicalProperties.new(1.4, 0.7, 0.35)
	if self.arriba then
		Fx.diana(Fx.suelo(r.Position), 7, 1.1)
		local v = (r.Position - desde) / 1.1
		b.AssemblyLinearVelocity = v + V(0, 0.5 * 196.2 * 1.1, 0)
	else
		b.AssemblyLinearVelocity = d * 34
	end
	Fx.sonido("rocas", 2)
	local ultimo = 0
	b.Touched:Connect(function(o)
		local yo = Players.LocalPlayer.Character
		if yo and o:IsDescendantOf(yo) and os.clock() - ultimo > 1 and b.AssemblyLinearVelocity.Magnitude > 12 then
			ultimo = os.clock()
			Fx.empujar(30, b.Position)
		end
	end)
	Debris:AddItem(b, 9)
end

function Rey:tic(dt: number, r: BasePart)
	local t = os.clock()
	self.corona.CFrame = CFrame.new(O + V(0, CIMA + 21.5 + math.sin(t * 1.6) * 1.2, 0)) * CFrame.Angles(0, t, 0)
	self.aro.CFrame = CFrame.new(O + V(0, CIMA + 0.9, 0)) * CFrame.Angles(0, -t * 0.3, 0)
	self.sigRoca -= dt
	self.sigRival -= dt
	-- Cada vez más difícil según los segundos que llevas.
	local dif = self.paso / self.TOTAL
	if self.sigRoca <= 0 then
		self.sigRoca = 8 - dif * 4.5 + math.random() * 2
		self:roca(r)
	end
	if self.sigRival <= 0 then
		self.sigRival = 15 - dif * 7
		if self.arriba and Rivales.cuantos() < 6 then
			local a = math.random() * math.pi * 2
			Rivales.nuevo({ vida = 14, fuerza = 24, vel = 16, pos = O + V(math.cos(a) * 21, CIMA + 8, math.sin(a) * 21) })
		end
	end
end

return Rey
