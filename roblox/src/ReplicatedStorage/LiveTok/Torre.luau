--!nonstrict
-- «Torre»: escalada en espiral de 300 escalones por cinco zonas, con un punto de control cada 25.
local Workspace = game:GetService("Workspace")
local TweenService = game:GetService("TweenService")
local RunService = game:GetService("RunService")

local Fx = require(script.Parent:WaitForChild("Fx"))
local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Meta = require(script.Parent:WaitForChild("Meta"))
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material

local Torre = {}
Torre.__index = Torre

local TOTAL = 300
local CADA_CONTROL = 25
local ORIGEN = V(0, 20, -3000)
local RADIO = 62
local GIRO = math.rad(10.5)
local SUBIDA = 3.4
Torre.TOTAL = TOTAL
Torre.nombre = "torre"

local ZONAS = {
	{ nombre = "Playa", losa = "losaPlaya", pilar = C(236, 206, 150), cielo = C(190, 225, 255), hora = 14, bruma = 1, cosas = { { "palmera", 0.95 }, { "palmera", 1.1 }, { "barril", 1.4 }, { "rocas", 0.9 } }, cristal = C(110, 226, 255) },
	{ nombre = "Selva", losa = "losaSelva", pilar = C(120, 176, 104), cielo = C(190, 240, 200), hora = 15.5, bruma = 1.8, cosas = { { "arbol", 1 }, { "arbol", 1.25 }, { "hongo", 1.1 }, { "tronco", 1 }, { "arbusto", 1.2 } }, cristal = C(130, 255, 150), aire = { tex = "hoja", color = { C(150, 220, 90), C(230, 200, 80) }, tam = { 0.7, 0.6 }, vida = { 3, 5 }, vel = { 1, 4 }, abre = 180, acel = V(1, -3, 0), rate = 14, giro = 120 } },
	{ nombre = "Volcán", losa = "losaVolcan", pilar = C(92, 70, 84), cielo = C(255, 140, 90), hora = 17.9, bruma = 3, cosas = { { "volcan", 0.42 }, { "cristales", 1.2, C(255, 120, 50) }, { "rocas", 1.1, C(120, 96, 110) }, { "antorcha", 1.3 } }, cristal = C(255, 120, 40), roca = C(96, 76, 90), aire = { tex = "brillo", color = { C(255, 220, 110), C(255, 90, 30) }, tam = { 0.5, 0 }, vida = { 2, 4 }, vel = { 1, 4 }, abre = 180, acel = V(0, 5, 0), rate = 26, luz = 1 } },
	{ nombre = "Hielo", losa = "losaHielo", pilar = C(178, 218, 246), cielo = C(226, 242, 255), hora = 10, bruma = 3, cosas = { { "pinoNieve", 1 }, { "pinoNieve", 1.25 }, { "hielo", 0.8 }, { "cristales", 1.2, C(150, 226, 255) } }, cristal = C(170, 236, 255), nieve = true, aire = { tex = "copo", tam = { 0.45, 0.45 }, transp = { 0.1, 0.1, 1 }, vida = { 3, 5 }, vel = { 1, 3 }, abre = 180, acel = V(0, -4, 0), rate = 34, luz = 0.5, giro = 90 } },
	{ nombre = "Espacio", losa = "losaEspacio", pilar = C(112, 84, 190), cielo = C(120, 80, 210), hora = 0.2, bruma = 0, cosas = { { "planeta", 1.5 }, { "satelite", 1.2 }, { "ovni", 1 }, { "meteorito", 1.4 }, { "cristales", 1.5, C(230, 120, 255) } }, cristal = C(236, 110, 255), flota = true, aire = { tex = "destello", color = { C(255, 255, 255), C(190, 150, 255) }, tam = { 0, 0.9, 0 }, vida = { 1.5, 3 }, vel = 0.5, abre = 180, rate = 30, luz = 1 } },
}

local function zonaDe(paso: number): number
	return math.clamp(math.floor(paso / (TOTAL / #ZONAS)) + 1, 1, #ZONAS)
end
-- Posición (también entre dos escalones) en la espiral.
local function lugar(paso: number): Vector3
	local a = paso * GIRO
	return ORIGEN + V(math.cos(a) * RADIO, paso * SUBIDA, math.sin(a) * RADIO)
end

function Torre.nuevo(ctx: any)
	local self = setmetatable({}, Torre)
	self.ctx = ctx
	self.carpeta = Instance.new("Folder")
	self.carpeta.Name = "Torre"
	self.escalones, self.zonas = {}, {}
	self.paso, self.control, self.zona = 0, 0, 0
	self.victorias, self.puesto = 0, 0
	self.moviendo, self.ganando, self.renacer = false, false, false
	self.viva = true
	self.cola = {}
	self:construir()
	self.carpeta.Parent = Workspace
	return self
end

function Torre:construir()
	local azar = Random.new(2026)
	-- Isla de salida con mar de verdad.
	Kit.terreno({
		centro = ORIGEN, radio = 128, y0 = -12, y1 = 28, agua = 8, pausa = true,
		altura = function(x, z)
			local r = math.sqrt(x * x + z * z) + math.noise(x / 30, z / 30, 5) * 12
			return 17.6 - math.clamp((r - 78) / 34, 0, 1) ^ 1.4 * 28 + math.max(0, 1 - r / 46) * 6
		end,
		material = function(x, z, h)
			return if h > 17 and x * x + z * z < 52 * 52 then M.Grass else M.Sand
		end,
	})
	Kit.mar(ORIGEN, 2048, 8, 256)
	for i = 1, 11 do
		local a = i / 11 * math.pi * 2
		local d = azar:NextNumber(70, 84)
		if math.abs(a) > 0.5 and math.abs(a - math.pi * 2) > 0.3 then
			Kit.malla(if i % 4 == 0 then "rocas" else "palmera", CFrame.new(ORIGEN.X + math.cos(a) * d, 16.4, ORIGEN.Z + math.sin(a) * d) * CFrame.Angles(0, a * 3, 0), azar:NextNumber(0.85, 1.2), { CastShadow = true, Parent = self.carpeta })
		end
	end

	-- Pilar central: roca apilada, con cristales que sobresalen y brillan.
	for i = 0, 26 do
		local z = zonaDe(i * 40 / SUBIDA)
		Kit.malla("pilar", CFrame.new(ORIGEN + V(0, i * 40 - 6, 0)) * CFrame.Angles(0, i * 1.7, 0), V(2.1, 1.02, 2.1), { Color = ZONAS[z].pilar, Parent = self.carpeta })
		local a = i * 2.4
		local c = Kit.malla("cristales", CFrame.new(ORIGEN + V(math.cos(a) * 24, i * 40 + 12, math.sin(a) * 24)) * CFrame.Angles(0, -a, 0) * CFrame.Angles(0, 0, -1.1), 2.1, { Color = ZONAS[z].cristal, Material = M.Neon, Parent = self.carpeta })
		Calidad.adorno(c, 2)
	end

	-- Islas flotantes por zona. Solo se cargan la zona actual y sus vecinas.
	for z, d in ZONAS do
		local f = Instance.new("Folder")
		f.Name = d.nombre
		self.zonas[z] = f
		for k = 1, 16 do
			local a = k * 2.39996 + z
			local r = azar:NextNumber(104, 168)
			local y = (z - 1 + (k - 0.5) / 16) * TOTAL / #ZONAS * SUBIDA
			local cf = CFrame.new(ORIGEN + V(math.cos(a) * r, y + azar:NextNumber(-8, 8), math.sin(a) * r)) * CFrame.Angles(0, azar:NextNumber(0, 6), 0)
			local grupo = Instance.new("Model")
			local e = azar:NextNumber(0.8, 1.35)
			local cosa = d.cosas[1 + k % #d.cosas]
			if not d.flota then
				if d.nieve then
					Kit.malla("losaHielo", cf * CFrame.new(0, -1.5 * 2, 0), V(2.4 * e, 2, 2.4 * e), { Parent = grupo })
				elseif d.roca then
					Kit.malla("roca", cf * CFrame.new(0, -3.4 * e, 0), V(2.9, 1.7, 2.9) * e, { Color = d.roca, Parent = grupo })
				else
					Kit.malla("isla", cf, e, { Parent = grupo })
				end
			end
			Kit.malla(cosa[1], cf * CFrame.new(0, -0.2, 0), cosa[2] * e, { Color = cosa[3] or Color3.new(1, 1, 1), Parent = grupo })
			if not d.flota and k % 2 == 0 then
				local otra = d.cosas[1 + (k + 1) % #d.cosas]
				Kit.malla(otra[1], cf * CFrame.new(5 * e, -0.3, 3 * e), otra[2] * e * 0.7, { Color = otra[3] or Color3.new(1, 1, 1), Parent = grupo })
			end
			grupo.Parent = f
			Calidad.adorno(grupo, if k % 4 == 0 then 1 elseif k % 2 == 0 then 2 else 3)
		end
		for k = 1, 5 do
			if z < 4 then
				local a = k * 1.3 + z
				local n = Kit.malla("nube", CFrame.new(ORIGEN + V(math.cos(a) * 210, (z - 0.8 + k * 0.17) * 204, math.sin(a) * 210)) * CFrame.Angles(0, -a, 0), azar:NextNumber(3, 5), { Transparency = 0.05, Parent = f })
				Calidad.adorno(n, 2)
			end
		end
	end

	for i = 0, TOTAL do
		local z = ZONAS[zonaDe(i)]
		local tipo, lado = "normal", 8
		if i == 0 or i == TOTAL then
			tipo, lado = "control", 14
		elseif i % CADA_CONTROL == 0 then
			tipo, lado = "control", 11
		elseif i > 30 then
			-- Más difícil cuanto más arriba, pero siempre se puede saltar.
			local d = azar:NextNumber()
			local dif = i / TOTAL
			if d < 0.10 + dif * 0.12 then
				tipo = "fragil"
			elseif d < 0.24 + dif * 0.22 then
				tipo, lado = "chico", 5.5
			elseif d > 0.96 then
				tipo = "resorte"
			end
		end
		local c = lugar(i)
		local cf = CFrame.lookAt(c, V(ORIGEN.X, c.Y, ORIGEN.Z)) * CFrame.new(0, -0.9, 0)
		local modelo = if tipo == "control" then "losaControl" elseif tipo == "resorte" then "trampolin" else z.losa
		local p = Kit.malla(modelo, cf, V(lado / 8, 1, lado / 8), { Name = "Escalon", CanCollide = true, CanQuery = true, CastShadow = true, Parent = self.carpeta })
		if tipo == "fragil" then
			p.Color = C(255, 196, 176)
			local g = Kit.humo({ Name = "Grieta", Size = V(7.4, 0.05, 7.4), CFrame = cf * CFrame.new(0, 1.64, 0), Transparency = 1, Parent = p })
			local d = Instance.new("Decal")
			d.Texture, d.Face, d.Color3, d.Transparency = Kit.tex.grieta, Enum.NormalId.Top, C(90, 20, 20), 0.15
			d.Parent = g
		elseif tipo == "control" then
			local meta = i == TOTAL
			local b = Kit.malla("bandera", cf * CFrame.new(lado / 2 - 1, 1.5, lado / 2 - 1), if meta then 1.5 else 0.8, { Color = if meta then C(255, 210, 60) else C(255, 110, 150), Parent = self.carpeta })
			b.Name = "Bandera"
			Kit.cartel(p, if meta then "META" elseif i == 0 then "SALIDA" else tostring(i), { ancho = if meta then 16 else 8, alto = if meta then 5 else 3, y = if meta then 14 else 9.5, color = if meta then C(255, 226, 92) else Color3.new(1, 1, 1) })
			if meta then
				Kit.malla("corona", cf * CFrame.new(0, 24, 0), 1.6, { Parent = self.carpeta })
			end
		end
		p:SetAttribute("paso", i)
		p:SetAttribute("tipo", tipo)
		self.escalones[i] = p
		if i % 60 == 0 then
			task.wait()
		end
	end
end

function Torre:sobre(paso: number): CFrame
	local p = lugar(paso)
	local sig = lugar(paso + 1)
	local desde = p + V(0, 4.2, 0)
	return CFrame.lookAt(desde, V(sig.X, desde.Y, sig.Z))
end

function Torre:empezar()
	self:poner(0)
	-- Hojas, brasas, nieve o estrellas alrededor de la cámara.
	self.aire = Kit.humo({ Name = "Aire", Size = V(70, 40, 70), Transparency = 1, Parent = self.carpeta })
	self.conexion = RunService.Heartbeat:Connect(function()
		self:vigilar()
		local cam = Workspace.CurrentCamera
		if cam then
			self.aire.CFrame = CFrame.new(cam.CFrame.Position + cam.CFrame.LookVector * 22)
		end
	end)
	task.spawn(function()
		while self.viva do
			local ev = table.remove(self.cola, 1)
			if ev then
				local ok, e = pcall(self.mover, self, ev)
				if not ok then
					warn("[LiveTok] " .. tostring(e))
					self.moviendo = false
				end
			else
				task.wait(0.05)
			end
		end
	end)
end

function Torre:poner(paso: number)
	local r = Fx.raiz()
	self.paso = paso
	self.puesto = os.clock() -- un respiro: no se rompe el escalón nada más llegar
	self.control = paso - paso % CADA_CONTROL
	if r then
		r.Anchored = false
		r.CFrame = self:sobre(paso)
		r.AssemblyLinearVelocity = Vector3.zero
	end
	self:avisar()
end

function Torre:avisar()
	local z = zonaDe(self.paso)
	if z ~= self.zona then
		self.zona = z
		local d = ZONAS[z]
		Fx.cielo(d.cielo, d.hora, d.bruma)
		self.ctx.zona(d.nombre)
		for i, f in self.zonas do
			f.Parent = if math.abs(i - z) <= 1 then self.carpeta else nil
		end
		if self.aire then
			self.aire:ClearAllChildren()
			if d.aire then
				Kit.emisor(self.aire, d.aire)
			end
		end
	end
	self.ctx.progreso(self.paso, TOTAL)
end

-- Cada cuadro: en qué escalón está, si cayó y los escalones especiales.
function Torre:vigilar()
	if self.moviendo or self.ganando then
		return
	end
	local r, h = Fx.raiz()
	if not r or not h then
		return
	end
	if r.Position.Y < lugar(self.control).Y - 30 or (self.paso > 0 and r.Position.Y < lugar(self.paso).Y - 45) or r.Position.Y < 9 then
		if self.renacer then
			self.renacer = false
			Fx.sonido("fuego", 2)
			self.ctx.aviso("🦅 ¡El fénix te devuelve al escalón " .. self.paso .. "!")
			self:poner(self.paso)
			Fx.plano("aro", r.CFrame, 3, 24, C(255, 170, 60), 0.6)
			return
		end
		Fx.sonido("caida", 1.5)
		-- La meta no guarda: si te tiran de ahí vuelves al control anterior.
		self.control = math.min(self.control, TOTAL - CADA_CONTROL)
		self.ctx.aviso(if self.control > 0 then "Vuelves al punto " .. self.control else "Vuelves a la salida")
		self:poner(self.control)
		return
	end
	local parms = RaycastParams.new()
	parms.FilterType = Enum.RaycastFilterType.Include
	parms.FilterDescendantsInstances = { self.carpeta }
	local toca = Workspace:Raycast(r.Position, V(0, -5, 0), parms)
	local paso = toca and toca.Instance:GetAttribute("paso")
	if not paso then
		return
	end
	local tipo = toca.Instance:GetAttribute("tipo")
	if tipo == "fragil" and os.clock() - self.puesto > 2.5 and not toca.Instance:GetAttribute("roto") then
		self:romper(toca.Instance, 0.9, 3)
	elseif tipo == "resorte" and h.FloorMaterial ~= M.Air and r.AssemblyLinearVelocity.Y < 5 then
		Fx.sonido("resorte")
		table.insert(self.cola, { a = "subir", n = 3, s = "resorte" })
		self.moviendo = true
	end
	if paso ~= self.paso then
		self.paso = paso
		local c = paso - paso % CADA_CONTROL
		if c > self.control and paso < TOTAL then
			self.control = c
			Fx.sonido("control")
			Fx.plano("aro", CFrame.new(toca.Position + V(0, 0.3, 0)), 4, 26, C(255, 220, 90), 0.7)
			Kit.rafaga(toca.Position + V(0, 1, 0), { tex = "destello", n = 24, color = { Color3.new(1, 1, 1), C(255, 214, 80) }, tam = { 1.6, 0 }, vida = { 0.6, 1.1 }, vel = { 12, 26 }, abre = 70, acel = V(0, -24, 0), luz = 1 })
			self.ctx.aviso("Punto de control " .. c)
		end
		self:avisar()
	end
	if paso == TOTAL then
		self:meta()
	end
end

function Torre:romper(p: BasePart, dura: number, vuelve: number)
	p:SetAttribute("roto", true)
	local color, cf = p.Color, p.CFrame
	TweenService:Create(p, TweenInfo.new(dura), { Color = C(255, 90, 70) }):Play()
	TweenService:Create(p, TweenInfo.new(0.06, Enum.EasingStyle.Linear, Enum.EasingDirection.Out, math.floor(dura / 0.12), true), { CFrame = cf * CFrame.new(0.14, 0, 0.1) }):Play()
	task.delay(dura, function()
		if not p.Parent then
			return
		end
		p.CanCollide = false
		Fx.sonido("rocas", 0.8, 1.3)
		Kit.rafaga(p.Position, { tex = "humo", n = 8, color = C(200, 180, 170), tam = { 1.5, 4 }, transp = { 0.2, 1 }, vida = 0.7, vel = 7, abre = 180 })
		TweenService:Create(p, TweenInfo.new(0.35, Enum.EasingStyle.Quad, Enum.EasingDirection.In), { Transparency = 1, CFrame = cf - V(0, 9, 0) }):Play()
		task.wait(vuelve)
		if not p.Parent then
			return
		end
		p.CFrame, p.Color, p.Transparency, p.CanCollide = cf, color, 0, true
		p:SetAttribute("roto", nil)
	end)
end

-- Llegó arriba: tiene que aguantar en la plataforma hasta que acabe la cuenta.
function Torre:meta()
	Meta.contar(self, function()
		local r = Fx.raiz()
		local d = r and r.Position - lugar(TOTAL)
		return d ~= nil and self.paso == TOTAL and (d * V(1, 0, 1)).Magnitude < 13 and d.Y > -4
	end, function()
		self:ganar()
	end)
end
function Torre:ganar()
	if self.ganando then
		return
	end
	self.ganando = true
	self.victorias += 1
	local r = Fx.raiz()
	if r then
		Fx.confeti(r.Position, 120)
		Fx.fuegos(12)
	end
	self.ctx.victoria(self.victorias, "¡LLEGASTE A LA CIMA!")
	task.delay(7, function()
		if self.viva then
			self.ganando = false
			self:poner(0)
		end
	end)
end

-- Viaje animado por la espiral. Mientras dura, el personaje va anclado (la física no estorba).
function Torre:mover(ev: any)
	self.moviendo = true
	local r = Fx.raiz()
	if not r or self.ganando then
		self.moviendo = false
		return
	end
	local desde = self.paso
	local hasta = if ev.a == "inicio" then 0 elseif ev.a == "final" then TOTAL elseif ev.a == "subir" then desde + ev.n else desde - ev.n
	hasta = math.clamp(hasta, 0, TOTAL)
	if hasta == desde then
		self.moviendo = false
		return
	end
	local dif = math.abs(hasta - desde)
	local dura = math.clamp(0.55 + dif * 0.035, 0.7, 4) * (if ev.s == "dragon" then 1.5 else 1)
	local quitar = Fx.viaje(r, ev.s, hasta > desde)
	r.Anchored = true
	local t0, ultimo = os.clock(), desde
	while self.viva do
		local k = math.min(1, (os.clock() - t0) / dura)
		local e = if k < 0.5 then 2 * k * k else 1 - (-2 * k + 2) ^ 2 / 2
		local p = desde + (hasta - desde) * e
		if not r.Parent then
			break
		end
		r.CFrame = self:sobre(p) + V(0, math.sin(k * math.pi) * math.min(9, 3 + dif * 0.4), 0)
		local entero = math.floor(p + 0.5)
		if entero ~= ultimo then
			ultimo = entero
			self.paso = entero
			self:avisar()
		end
		if k >= 1 then
			break
		end
		RunService.RenderStepped:Wait()
	end
	quitar()
	if not self.viva then
		return
	end
	-- El punto de control se queda en el último alcanzado hacia abajo, para que bajar cuente de verdad.
	self:poner(hasta)
	Fx.plano("onda", CFrame.new(lugar(hasta) + V(0, 0.9, 0)), 3, 16, Color3.new(1, 1, 1), 0.4)
	task.wait(0.12)
	self.moviendo = #self.cola > 0
end

-- Devuelve true si la acción es de este mapa (las demás las hacen los módulos comunes).
function Torre:accion(ev: any): boolean
	if ev.a == "subir" or ev.a == "bajar" or ev.a == "inicio" or ev.a == "final" then
		-- Movimientos seguidos en la misma dirección se juntan para no hacer cola eterna.
		local u = self.cola[#self.cola]
		if u and u.a == ev.a and (ev.a == "subir" or ev.a == "bajar") then
			u.n = math.min(TOTAL, u.n + ev.n)
		elseif #self.cola < 40 then
			table.insert(self.cola, table.clone(ev))
		end
		return true
	elseif ev.a == "tnt" then
		local centro = self.paso
		Fx.tnt(function(pos)
			Fx.empujar(22, pos)
			for i = math.max(1, centro - 2), math.min(TOTAL - 1, centro + 4) do
				local p = self.escalones[i]
				if p and p:GetAttribute("tipo") ~= "control" and not p:GetAttribute("roto") then
					self:romper(p, 0.12, 4)
				end
			end
		end)
		return true
	end
	return false
end

function Torre:reaparece()
	self.cola = {}
	self.moviendo = false
	self:poner(self.control)
end

function Torre:cerrar()
	self.viva = false
	if self.conexion then
		self.conexion:Disconnect()
	end
	local r = Fx.raiz()
	if r then
		r.Anchored = false
	end
	for _, f in self.zonas do
		Calidad.olvidar(f)
		f:Destroy()
	end
	Calidad.olvidar(self.carpeta)
	self.carpeta:Destroy()
end

return Torre
