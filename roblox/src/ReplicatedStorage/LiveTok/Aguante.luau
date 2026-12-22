--!nonstrict
-- Base de los juegos de «aguantar segundos» (Rey de la Montaña e Isla de Desastres).
-- Cada juego define: ORIGEN, TOTAL, META (texto), construir(), salida(), destino(sube), cuenta(r), tic(seg), PENA.
local RunService = game:GetService("RunService")
local Workspace = game:GetService("Workspace")

local Fx = require(script.Parent:WaitForChild("Fx"))
local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Meta = require(script.Parent:WaitForChild("Meta"))
local V = Vector3.new

local Aguante = {}
Aguante.__index = Aguante

function Aguante.crear(clase: any, ctx: any)
	local self = setmetatable({}, clase)
	self.ctx = ctx
	self.carpeta = Instance.new("Folder")
	self.carpeta.Name = clase.nombre
	self.paso, self.victorias, self.reloj, self.vidaTotal = 0, 0, 0, 0
	self.moviendo, self.ganando, self.renacer = false, false, false
	self.viva = true
	self.cola = {}
	self:construir()
	self.carpeta.Parent = Workspace
	return self
end

function Aguante:puntos(n: number)
	self.paso = math.clamp(n, 0, self.TOTAL)
	self.ctx.progreso(math.floor(self.paso), self.TOTAL)
	if self.paso >= self.TOTAL and not self.moviendo then
		Meta.contar(self, function()
			local r = Fx.raiz()
			return r ~= nil and self.paso >= self.TOTAL and r.Position.Y > self.AGUA and self:cuenta(r)
		end, function()
			self:ganar()
		end)
	end
end

function Aguante:colocar()
	local r = Fx.raiz()
	if r then
		r.Anchored = false
		r.CFrame = self:salida()
		r.AssemblyLinearVelocity = Vector3.zero
	end
end

function Aguante:empezar()
	self:colocar()
	self:puntos(0)
	self.conexion = RunService.Heartbeat:Connect(function(dt)
		self.vidaTotal += dt
		if self.moviendo or self.ganando then
			return
		end
		local r = Fx.raiz()
		if not r then
			return
		end
		if r.Position.Y < self.AGUA then
			self:caer()
			return
		end
		if self:cuenta(r) then
			self.reloj += dt
			if self.reloj >= 1 or self.paso >= self.TOTAL then
				self.reloj = math.max(0, self.reloj - 1)
				self:puntos(self.paso + 1)
			end
		end
		self:tic(dt, r)
	end)
	task.spawn(function()
		while self.viva do
			local ev = table.remove(self.cola, 1)
			if ev then
				local ok, e = pcall(self.mover, self, ev)
				if not ok then
					warn("[LiveTok] " .. tostring(e))
				end
				self.moviendo = false
			else
				task.wait(0.05)
			end
		end
	end)
end

function Aguante:caer()
	Fx.sonido("caida", 1.5)
	if self.renacer then
		self.renacer = false
		Fx.sonido("fuego", 2)
		self.ctx.aviso("🦅 ¡El fénix te salva! No pierdes segundos")
	else
		self.ctx.aviso("¡Al agua! −" .. self.PENA .. " segundos")
		self:puntos(self.paso - self.PENA)
	end
	self:colocar()
end

-- Vuelo en arco con la animación del estilo.
function Aguante:volar(ev: any, hasta: Vector3, sube: boolean, dura: number, alto: number)
	local r = Fx.raiz()
	if not r then
		return
	end
	local a = r.Position
	local quitar = Fx.viaje(r, ev.s, sube)
	r.Anchored = true
	local t0 = os.clock()
	local mira = (hasta - a) * V(1, 0, 1)
	mira = if mira.Magnitude > 1 then mira.Unit else r.CFrame.LookVector * V(1, 0, 1)
	while self.viva and r.Parent do
		local k = math.min(1, (os.clock() - t0) / dura)
		local e = if k < 0.5 then 2 * k * k else 1 - (-2 * k + 2) ^ 2 / 2
		local p = a:Lerp(hasta, e) + V(0, math.sin(k * math.pi) * alto, 0)
		r.CFrame = CFrame.lookAt(p, p + mira)
		if k >= 1 then
			break
		end
		RunService.RenderStepped:Wait()
	end
	quitar()
	if self.viva and r.Parent then
		r.Anchored = false
		r.AssemblyLinearVelocity = Vector3.zero
		Fx.plano("onda", CFrame.new(hasta - V(0, 2.4, 0)), 3, 20, Color3.new(1, 1, 1), 0.45)
	end
end

function Aguante:mover(ev: any)
	if self.ganando then
		return
	end
	self.moviendo = true
	local sube = ev.a == "subir" or ev.a == "final"
	self:volar(ev, self:destino(sube, ev.a), sube, if ev.s == "dragon" then 2.4 else 1.3, if sube then 26 else 18)
	if not self.viva then
		return
	end
	if ev.a == "inicio" then
		self:puntos(0)
	elseif ev.a == "final" then
		self:puntos(self.TOTAL)
	else
		self:puntos(self.paso + (if sube then ev.n else -ev.n))
	end
	self.ctx.cambio(if ev.a == "inicio" then "A CERO" elseif ev.a == "final" then "¡META!" else (if sube then "+" else "−") .. ev.n .. " s", sube)
	task.wait(0.1)
end

function Aguante:ganar()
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
	self.ctx.victoria(self.victorias, self.META)
	task.delay(7, function()
		if self.viva then
			self.ganando = false
			self.vidaTotal = 0
			self:puntos(0)
			self:colocar()
		end
	end)
end

function Aguante:accion(ev: any): boolean
	if ev.a == "subir" or ev.a == "bajar" or ev.a == "inicio" or ev.a == "final" then
		local u = self.cola[#self.cola]
		if u and u.a == ev.a and (ev.a == "subir" or ev.a == "bajar") then
			u.n = math.min(self.TOTAL, u.n + ev.n)
		elseif #self.cola < 40 then
			table.insert(self.cola, table.clone(ev))
		end
		return true
	end
	return false
end

function Aguante:reaparece()
	self.cola = {}
	self.moviendo = false
	self:colocar()
end

function Aguante:cerrar()
	self.viva = false
	if self.conexion then
		self.conexion:Disconnect()
	end
	local r = Fx.raiz()
	if r then
		r.Anchored = false
	end
	Calidad.olvidar(self.carpeta)
	self.carpeta:Destroy()
end

return Aguante
