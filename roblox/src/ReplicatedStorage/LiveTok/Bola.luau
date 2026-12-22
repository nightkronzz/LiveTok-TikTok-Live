--!nonstrict
-- «Bola Loca»: ruedas 300 metros dentro de una bola de cristal. Dulcería, juguetes y neón espacial.
-- La bola es física de verdad: baja sola las cuestas, coge velocidad en los turbos y los obstáculos la lanzan lejos.
local Workspace = game:GetService("Workspace")

local Fx = require(script.Parent:WaitForChild("Fx"))
local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Cine = require(script.Parent:WaitForChild("Cine"))
local Efectos = require(script.Parent:WaitForChild("Efectos"))
local Ruta = require(script.Parent:WaitForChild("Ruta"))
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material

local B = Ruta.heredar()
B.nombre = "bola"
B.TOTAL, B.CONTROL, B.UNI = 300, 30, "m"
B.META = "¡LA BOLA LLEGÓ A LA META!"
B.ORIGEN = V(0, 0, 4200)
B.LARGO = 4
B.AGUA = 0
B.ANCHO = 40
B.CAIDA = 26
B.RMETA = 20
B.ALTO = 5 -- radio de la bola
local O = B.ORIGEN
local RADIO = 4.6
B.ZONAS = {
	{ hasta = 100, nombre = "Valle Dulce", cielo = C(255, 214, 236), hora = 12.5, bruma = 1.4, aire = { tex = "destello", color = { C(255, 190, 220), C(255, 246, 190) }, tam = { 0, 0.6, 0 }, vida = { 2, 4 }, vel = 2, abre = 180, rate = 10, luz = 1 } },
	{ hasta = 200, nombre = "País de los Juguetes", cielo = C(196, 230, 255), hora = 15.5, bruma = 1.2 },
	{ hasta = 301, nombre = "Pista Galáctica", cielo = C(120, 90, 230), hora = 0.2, bruma = 0.8, aire = { tex = "destello", color = { C(120, 240, 255), C(255, 110, 230), C(255, 240, 150) }, tam = { 0, 0.9, 0 }, vida = { 1, 2.4 }, vel = 2, abre = 180, rate = 26, luz = 1 } },
}
function B.lugar(p: number): Vector3
	return O + V(math.sin(p / 26) * 44 + math.sin(p / 11) * 8, 96 + math.sin(p / 17) * 9 - p * 0.16, -p * 4)
end
-- Ancho de la pista en cada punto.
local function ancho(p: number): number
	if p < 12 or p > 288 or p % 30 < 5 then
		return 26
	end
	return ({ 22, 18, 15 })[math.min(3, 1 + math.floor(p / 100))]
end

function B.nuevo(ctx: any)
	return Ruta.crear(B, ctx)
end

local TONOS = {
	{ C(208, 92, 142), C(226, 146, 112), C(140, 84, 200) },
	{ C(56, 138, 210), C(224, 166, 72), C(224, 86, 70) },
	{ C(66, 44, 130), C(96, 66, 180), C(120, 240, 255) },
}

function B:construir()
	local azar = Random.new(9)
	self:terreno(128, -1408, -20, 40, function(x, z)
		return -7 + math.max(-9, math.noise(x / 60, z / 60, 6.4) * 34)
	end, function(_, _, h)
		return if h < 3 then M.Sand elseif h > 16 then M.LeafyGrass else M.Grass
	end)
	-- ───── Pista
	local paso = 2.5
	for p = -7.5, 306, paso do
		local z = math.clamp(math.floor(p / 100) + 1, 1, 3)
		local t = TONOS[z]
		local w = ancho(p + paso / 2)
		local cf, largo = self:tramo(p, p + paso)
		local par = math.floor(p / paso + 0.01) % 2 == 0
		Kit.pieza({ Name = "Piso", Size = V(w, 2, largo + 1.2), CFrame = cf * CFrame.new(0, if par then -1 else -1.05, 0), Color = if par then t[1] else t[2], CastShadow = true, Parent = self:sec(p) })
		-- Bordillo: solo en curvas y descansos, para que se pueda caer en las rectas.
		local curva = math.abs(math.cos(p / 26) * 44 / 26 + math.cos(p / 11) * 8 / 11) > 1.35
		local borde = curva or p < 12 or p > 284 or p % 30 < 5
		for _, s in { -1, 1 } do
			Kit.pieza({ Name = "Borde", Size = V(1.4, if borde then 4.4 else 2.5, largo + 1.4), CFrame = cf * CFrame.new(s * (w / 2 + 0.5), if borde then 0.9 else -0.9, 0), Color = if z == 3 then t[3]:Lerp(C(40, 60, 190), 0.45) else t[3], Material = if z == 3 then M.Neon else M.SmoothPlastic, CastShadow = true, Parent = self:sec(p) })
			if borde then
				self:solido(p, cf * CFrame.new(s * (w / 2 + 0.5), 6, 0), V(1.4, 10, largo + 1.4)).Name = "Muro"
			end
		end
		if math.floor(p / paso + 0.01) % 6 == 0 and p > 0 then
			-- Columna que sostiene la pista.
			local base = cf.Position
			Kit.humo({ Shape = Enum.PartType.Cylinder, Size = V(base.Y - 2, 4, 4), CFrame = CFrame.new(base.X, base.Y / 2 - 2, base.Z) * CFrame.Angles(0, 0, math.rad(90)), Color = t[2], Parent = self:sec(p) })
		end
	end
	self:solido(0, self:en(-6.5, 0, 6), V(30, 16, 2)).Name = "Muro"
	self:solido(300, self:en(304.5, 0, 6), V(30, 16, 2)).Name = "Muro"
	for q = 0, 270, 30 do
		-- Arco de control con números.
		local cf = self:en(q + 2)
		local color = Color3.fromHSV(q / 300, 0.6, 1)
		for _, s in { -1, 1 } do
			Kit.humo({ Shape = Enum.PartType.Cylinder, Size = V(17, 2, 2), CFrame = cf * CFrame.new(s * 14.6, 8, 0) * CFrame.Angles(0, 0, math.rad(90)), Color = color, CastShadow = true, Parent = self:sec(q) })
			Kit.humo({ Shape = Enum.PartType.Ball, Size = V(4, 4, 4), CFrame = cf * CFrame.new(s * 14.6, 17, 0), Color = C(255, 246, 214), Parent = self:sec(q) })
		end
		local tabla = Kit.humo({ Size = V(28, 5, 1), CFrame = cf * CFrame.new(0, 17, 0), Color = C(56, 36, 104), CastShadow = true, Parent = self:sec(q) })
		Kit.rotulo(tabla, if q == 0 then "¡A RODAR!" else q .. " m", C(255, 226, 92), Enum.NormalId.Back)
	end

	-- ───── Obstáculos, cada 30 metros tres
	local RONDAS = {
		{ "rodillo", "turbo", "martillo" }, { "minas", "rodillo", "turbo" }, { "martillo", "minas", "rampa" },
		{ "rodillo", "martillo", "turbo" }, { "cubos", "rampa", "minas" }, { "martillo", "rodillo", "cubos" }, { "turbo", "martillo", "minas" },
		{ "minas", "rampa", "martillo" }, { "rodillo", "minas", "turbo" }, { "martillo", "rodillo", "minas" },
	}
	for k, ronda in RONDAS do
		for i, tipo in ronda do
			local p = (k - 1) * 30 + 9 + (i - 1) * 7.2
			if p < 291 then
				self["pon_" .. tipo](self, p, ancho(p), azar)
			end
		end
	end

	-- ───── Decorado
	for k = 0, 59 do
		local p = 2 + k * 5
		local s = if k % 2 == 0 then 1 else -1
		local x = s * (ancho(p) / 2 + azar:NextNumber(12, 34))
		local y = azar:NextNumber(-20, -4)
		if p < 100 then
			local n = ({ "paleta", "baston", "dona", "nube", "paleta" })[k % 5 + 1]
			local m = self:pon(n, p, x, if n == "dona" then y + 14 else y, if n == "dona" then k else 0, azar:NextNumber(1.2, 2), nil, if k % 3 == 0 then 1 else 2)
			if n == "dona" then
				self:flota(p, m, k)
			end
		elseif p < 200 then
			local n = ({ "lapiz", "cubo", "libro", "trofeo", "trenJuguete", "ficha1", "taza" })[k % 7 + 1]
			local m = self:pon(n, p, x + s * 6, y + 2, k, ({ lapiz = 0.8, cubo = 1.7, libro = 0.8, trofeo = 0.9, trenJuguete = 1.4, ficha1 = 2, taza = 0.8 })[n], if n == "cubo" or n == "libro" or n == "ficha1" then { Color = Color3.fromHSV((k * 0.17) % 1, 0.6, 1) } else nil, if k % 3 == 0 then 1 else 2)
			self:flota(p, m, k)
		else
			local n = ({ "anillo", "cristales", "planeta" })[k % 3 + 1]
			if n == "planeta" then
				local e = azar:NextNumber(12, 24)
				local b = Kit.humo({ Shape = Enum.PartType.Ball, Size = V(e, e, e), CFrame = self:en(p, x * 1.7, y + 26), Color = Color3.fromHSV((k * 0.21) % 1, 0.55, 1), Parent = self:sec(p) })
				Kit.malla("anillo", b.CFrame * CFrame.Angles(0.5, 0, 0.3), e / 9, { Color = C(255, 230, 160), Parent = self:sec(p) })
			else
				local m = self:pon(n, p, x, y + 12, k, azar:NextNumber(1, 2), { Color = Color3.fromHSV((k * 0.21) % 1, 0.6, 1), Material = M.Neon }, if k % 2 == 0 then 1 else 2)
				self:flota(p, m, k)
			end
		end
	end
	for k = 1, 9 do
		Calidad.adorno(Kit.malla("nube", self:en(k * 30, (if k % 2 == 0 then 1 else -1) * 110, azar:NextNumber(-30, 30)), 3 + k % 3, { Parent = self:sec(k * 30) }), 2)
	end
	self:arcoMeta(26)
end
function B:flota(p: number, m: BasePart, f: number)
	local c = m.CFrame
	self:movil(p, function(t)
		m.CFrame = c * CFrame.new(0, math.sin(t * 0.8 + f) * 1.8, 0) * CFrame.Angles(0, t * 0.25, 0)
	end)
end

-- ───── Obstáculos
function B:choca(p: number, m: BasePart, radio: number, fuerza: number, color: Color3)
	return function(r: BasePart)
		local d = r.Position - m.Position
		if d.Magnitude < radio + RADIO and self:golpe(m.Position, fuerza, 0.55) then
			Kit.rafaga(m.Position + d / 2, { tex = "destello", n = 18, color = color, tam = { 1.6, 0 }, vida = 0.6, vel = 24, abre = 180, luz = 1 })
			Fx.sonido("bote")
		end
	end
end
function B:pon_martillo(p: number, w: number)
	local cf = self:en(p, 0, 21)
	local sec = self:sec(p)
	for _, s in { -1, 1 } do
		Kit.humo({ Shape = Enum.PartType.Cylinder, Size = V(26, 1.6, 1.6), CFrame = cf * CFrame.new(s * (w / 2 + 3), -9, 0) * CFrame.Angles(0, 0, math.rad(90)), Color = C(120, 96, 190), CastShadow = true, Parent = sec })
	end
	Kit.humo({ Shape = Enum.PartType.Cylinder, Size = V(w + 8, 1.5, 1.5), CFrame = cf * CFrame.new(0, 3, 0), Color = C(255, 214, 90), CastShadow = true, Parent = sec })
	local m = Kit.malla("martillo", cf, 1, { CastShadow = true, Parent = sec })
	-- La cabeza está en el origen del modelo y el eje, 15 más arriba.
	local rel = CFrame.new(0, -15, 0) * Kit.centro("martillo", 1)
	local eje = cf * CFrame.new(0, 3, 0)
	local cabeza = Kit.humo({ Size = V(1, 1, 1), Transparency = 1, CFrame = cf, Parent = sec })
	local da = self:choca(p, cabeza, 3.8, 62, C(255, 200, 90))
	self:movil(p, function(t, _, r)
		local a = eje * CFrame.Angles(0, 0, math.sin(t * 2.1 + p) * 1.05)
		m.CFrame = a * rel
		cabeza.CFrame = a * CFrame.new(0, -15, 0)
		if r then
			da(r)
		end
	end)
end
function B:pon_minas(p: number, w: number)
	for k = 0, if p < 150 then 1 else 2 do
		local cf = self:en(p + k * 2, 0, 4.2)
		local m = Kit.malla("mina", cf, 0.66, { CastShadow = true, Parent = self:sec(p) })
		local da = self:choca(p, m, 2.1, 50, C(255, 110, 140))
		self:movil(p, function(t, _, r)
			m.CFrame = cf * CFrame.new(math.sin(t * 1.5 + k * 1.3) * (w / 2 - 3), math.sin(t * 3 + k) * 0.6, 0) * CFrame.Angles(t, t * 0.7, 0)
			if r then
				da(r)
			end
		end)
	end
end
function B:pon_rodillo(p: number, w: number)
	-- Rodillo atravesado que deja libre un lado y va cambiando.
	local cf = self:en(p, 0, 3)
	local m = Kit.malla("rodillo", cf, V(w * 0.4 / 21, 1, 1), { CastShadow = true, Parent = self:sec(p) })
	local rel = Kit.centro("rodillo", V(w * 0.4 / 21, 1, 1))
	self:movil(p, function(t, _, r)
		local x = math.sin(t * 1.05 + p) * w * 0.3
		local a = cf * CFrame.new(x, 0, 0)
		m.CFrame = a * CFrame.Angles(t * 5, 0, 0) * rel
		if r then
			local q = a:PointToObjectSpace(r.Position)
			if math.abs(q.X) < w * 0.2 + 2.4 and math.abs(q.Z) < 3 + RADIO * 0.7 and q.Y < 6.4 and q.Y > -3 then
				if self:golpe(a * V(q.X * 0.7, 0, -4), 48, 0.6) then
					Fx.sonido("bote")
				end
			end
		end
	end)
end
function B:pon_cubos(p: number, w: number)
	-- Cubos de juguete que caen y rebotan en su sitio.
	for k = 0, 2 do
		local cf = self:en(p + k * 1.8, (k - 1) * (w / 2 - 4), 0)
		local m = Kit.malla("cubo", cf, 0.7, { Color = ({ C(255, 110, 110), C(255, 206, 80), C(120, 214, 140) })[k + 1], CastShadow = true, Parent = self:sec(p) })
		local rel = Kit.centro("cubo", 0.7)
		local da = self:choca(p, m, 3, 48, C(255, 240, 160))
		self:movil(p, function(t, _, r)
			local f = (t * 0.7 + k * 0.33) % 1
			m.CFrame = cf * CFrame.new(0, math.abs(math.sin(f * math.pi)) * 13, 0) * rel
			if r then
				da(r)
			end
		end)
	end
end
function B:pon_turbo(p: number)
	for k = 0, 1 do
		local q = p + k * 2.4
		local cf, _l = self:tramo(q - 1, q + 1)
		local x = if k == 0 then -3 else 3
		Kit.malla("placaTurbo", cf * CFrame.new(x, 0.05, 0), 0.9, { Material = M.SmoothPlastic, Parent = self:sec(p) })
		self:movil(p, function(_, _, r)
			if r and self.cuerpo then
				local d = cf:PointToObjectSpace(r.Position)
				if math.abs(d.X - x) < 6.4 and math.abs(d.Z) < 5 and math.abs(d.Y) < 8 and os.clock() - (self.turbo or 0) > 0.8 then
					self.turbo = os.clock()
					self.cuerpo.AssemblyLinearVelocity = cf.LookVector * 74 + V(0, 5, 0)
					Fx.sonido("cohete", nil, 1.3)
					Cine.lineas(0.5)
				end
			end
		end)
	end
end
function B:pon_rampa(p: number, w: number)
	-- Rampa con hueco: se pasa con velocidad.
	local cf = self:en(p)
	Kit.pieza({ Clase = "WedgePart", Name = "Rampa", Size = V(w - 2, 3.4, 11), CFrame = cf * CFrame.new(0, 1.5, 0) * CFrame.Angles(0, math.pi, 0), Color = C(255, 206, 80), CastShadow = true, Parent = self:sec(p) })
	for k = -1, 1 do
		Kit.humo({ Size = V(1.2, 0.2, 7), CFrame = cf * CFrame.new(k * 4, 1.8, 0) * CFrame.Angles(math.atan2(3.4, 11), 0, 0), Color = C(255, 110, 120), Material = M.Neon, Parent = self:sec(p) })
	end
end

-- ───── La bola
function B:crearBola()
	local r, h = Fx.raiz()
	if not r or not h or self.cuerpo and self.cuerpo.Parent then
		return
	end
	local b = Instance.new("Part")
	b.Name = "BolaJugador"
	b.Shape = Enum.PartType.Ball
	b.Size = Vector3.one * RADIO * 2
	b.Material, b.Color, b.Transparency = M.Glass, C(170, 226, 255), 0.62
	b.CustomPhysicalProperties = PhysicalProperties.new(0.5, 1.1, 0.35, 1, 1)
	b.CFrame = CFrame.new(r.Position)
	b.Parent = Fx.carpeta
	-- La bola no choca con quien va dentro.
	for _, x in r.Parent:GetDescendants() do
		if x:IsA("BasePart") then
			local n = Instance.new("NoCollisionConstraint")
			n.Part0, n.Part1, n.Parent = b, x, b
		end
	end
	-- Dos aros de color para que se note cómo rueda.
	for i, g in { CFrame.new(), CFrame.Angles(math.rad(90), 0, 0) } do
		local a = Kit.malla("anillo", b.CFrame * g, V(0.96, 0.42, 0.96) * RADIO / 4.4, { Color = if i == 1 then C(255, 110, 165) else C(255, 206, 80), Material = M.SmoothPlastic, Parent = b })
		a.Anchored, a.Massless, a.CanCollide = false, true, false
		local w = Instance.new("WeldConstraint")
		w.Part0, w.Part1, w.Parent = b, a, a
	end
	self.cuerpo = b
end
function B:quitarBola()
	if self.cuerpo then
		self.cuerpo:Destroy()
		self.cuerpo = nil
	end
	local _, h = Fx.raiz()
	if h then
		h.PlatformStand = false
	end
end

local ControlModule: any
local function mando(): Vector3
	if not ControlModule then
		local ok, m = pcall(function()
			return require(game:GetService("Players").LocalPlayer.PlayerScripts.PlayerModule):GetControls()
		end)
		ControlModule = if ok then m else false
	end
	return if ControlModule then ControlModule:GetMoveVector() else V()
end

function B:tic(dt: number, r: BasePart, h: Humanoid)
	if not self.cuerpo or not self.cuerpo.Parent then
		self.cuerpo = nil
		self:crearBola()
	end
	local b = self.cuerpo
	if not b then
		return
	end
	-- Mientras un viaje mueve al jugador, la bola lo acompaña quieta.
	if r.Anchored then
		b.Anchored = true
		b.CFrame = CFrame.new(r.Position) * b.CFrame.Rotation
		self.volvio = true
		return
	elseif b.Anchored or self.volvio then
		b.Anchored = false
		self.volvio = false
		self.velPrev = nil
		r.AssemblyLinearVelocity = V()
		b.CFrame = CFrame.new(r.Position)
		b.AssemblyLinearVelocity, b.AssemblyAngularVelocity = V(), V()
	end
	-- Los empujones de los poderes llegan como velocidad del personaje: se pasan a la bola.
	local av = r.AssemblyLinearVelocity - (self.velPrev or V())
	if (r.Position - b.Position).Magnitude > 9 then
		b.CFrame = CFrame.new(r.Position)
		b.AssemblyLinearVelocity = V()
	elseif av.Magnitude > 16 then
		b.AssemblyLinearVelocity += av * 0.9
	end
	-- Dirección según la cámara.
	local cam = Workspace.CurrentCamera
	local m = mando()
	local dir = V()
	local prueba = game:GetService("RunService"):IsStudio() and game:GetService("Players").LocalPlayer:GetAttribute("Rumbo")
	if prueba then
		-- Solo en Studio: rumbo fijado por las pruebas.
		dir = prueba
	elseif cam and m.Magnitude > 0.05 then
		local _, y = cam.CFrame:ToOrientation()
		dir = (CFrame.Angles(0, y, 0) * m) * V(1, 0, 1)
	end
	local k = math.max(0, h.WalkSpeed) / 16
	local v = b.AssemblyLinearVelocity
	local plano = v * V(1, 0, 1)
	local tope = 34 * k
	local suelo = self.enSuelo
	if dir.Magnitude > 0.05 and k > 0.05 then
		local quiero = dir.Unit * math.min(1, dir.Magnitude) * tope
		local falta = quiero - plano
		-- Más fácil frenar y girar que acelerar; en el aire, la mitad de control.
		local a = math.min(falta.Magnitude, (if plano:Dot(dir) < 0 then 95 else 62) * dt * (if suelo then 1 else 0.5) * math.max(1, k))
		if plano.Magnitude < tope or plano:Dot(dir) < plano.Magnitude * 0.8 then
			v += falta.Unit * a
		end
	else
		v -= plano * math.min(1, dt * (if suelo then 0.9 else 0.1))
	end
	if k <= 0.05 then
		v = V(0, math.min(0, v.Y), 0)
	end
	-- Salto (también el de la barra espaciadora).
	if h.Jump and suelo and os.clock() - (self.salto or 0) > 0.45 then
		self.salto = os.clock()
		v = V(v.X, 48 * math.sqrt(math.max(0.2, h.JumpHeight / 7.2)), v.Z)
		Fx.sonido("bote", nil, 1.3)
	end
	b.AssemblyLinearVelocity = v
	-- El personaje flota en el centro, corriendo hacia donde va.
	h.PlatformStand = true
	local mira = if plano.Magnitude > 3 then plano.Unit else (r.CFrame.LookVector * V(1, 0, 1)).Unit
	local giro = CFrame.lookAt(V(), mira)
	local ahora = CFrame.new(b.Position + v * dt * 0.5 - V(0, 1.1, 0)) * (r.CFrame.Rotation:Lerp(giro, math.min(1, dt * 9)))
	r.CFrame = ahora
	r.AssemblyLinearVelocity = v
	r.AssemblyAngularVelocity = V()
	self.velPrev = v
	-- Suelo y sonido de caída
	local toca = Workspace:Raycast(b.Position, V(0, -(RADIO + 1.1), 0), self.rayo)
	self.enSuelo = toca ~= nil
	local gordo = if Efectos.activo("gigante") then 1.45 elseif Efectos.activo("mini") then 0.62 else 1
	if self.gordo ~= gordo then
		self.gordo = gordo
		b.Size = Vector3.one * RADIO * 2 * gordo
	end
end

function B:reaparece()
	self:quitarBola()
	self.velPrev = nil
	Ruta.reaparece(self)
end
function B:alCerrar()
	self:quitarBola()
end

return B
