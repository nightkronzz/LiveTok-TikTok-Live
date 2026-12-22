--!nonstrict
-- Rivales: gelatinas saltarinas con el nombre del espectador. Persiguen y empujan. Si les caes encima, desaparecen.
local RunService = game:GetService("RunService")

local Kit = require(script.Parent:WaitForChild("Kit"))
local Fx = require(script.Parent:WaitForChild("Fx"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local V, C = Vector3.new, Color3.fromRGB

local Rivales = {}
local vivos = {}
local COLORES = { C(255, 107, 129), C(120, 224, 120), C(96, 178, 255), C(255, 190, 70), C(196, 130, 255) }
local MAX = 14

local function quitar(s: any, puf: boolean)
	if s.muerto then
		return
	end
	s.muerto = true
	if puf then
		Fx.sonido("puf", 1)
		Kit.rafaga(s.pos, { tex = "humo", n = 12, color = { Color3.new(1, 1, 1), s.color }, tam = { 1.5, 4 }, transp = { 0, 1 }, vida = { 0.4, 0.8 }, vel = { 8, 18 }, abre = 180, arrastre = 3 })
	end
	s.p:Destroy()
end

-- o: nombre, vida (s), vel, fuerza, esc, pos
function Rivales.nuevo(o: any)
	local r = Fx.raiz()
	if not r then
		return
	end
	while #vivos >= (if Calidad.nivel == 1 then 7 else MAX) do
		quitar(table.remove(vivos, 1), true)
	end
	local a = math.random() * math.pi * 2
	local pos = o.pos or r.Position + V(math.cos(a) * 20, 8, math.sin(a) * 20)
	local color = COLORES[math.random(#COLORES)]
	local e = o.esc or 0.8
	local p = Fx.malla("slime", CFrame.new(pos), e, { Color = color, CastShadow = true })
	if o.nombre then
		Kit.cartel(p, o.nombre, { ancho = 9, alto = 2, y = 3.4 * e + 1, fuente = Enum.Font.FredokaOne, lejos = 120 })
	end
	Kit.rafaga(pos, { tex = "humo", n = 8, color = Color3.new(1, 1, 1), tam = { 1, 3.4 }, transp = { 0.1, 1 }, vida = 0.6, vel = 10, abre = 180, arrastre = 3 })
	table.insert(vivos, { p = p, pos = pos, v = V(), color = color, e = e, fin = os.clock() + (o.vida or 15), vel = o.vel or 15, fuerza = o.fuerza or 20, golpe = 0, base = p.Size, aplasta = 1 })
	Fx.sonido("slime")
end

function Rivales.cuantos(): number
	return #vivos
end
function Rivales.limpiar()
	for _, s in vivos do
		quitar(s, false)
	end
	table.clear(vivos)
end

RunService.Heartbeat:Connect(function(dt)
	if #vivos == 0 then
		return
	end
	dt = math.min(dt, 0.05)
	local r, h = Fx.raiz()
	local ahora = os.clock()
	for i = #vivos, 1, -1 do
		local s = vivos[i]
		if ahora > s.fin or not s.p.Parent then
			quitar(s, s.p.Parent ~= nil)
			table.remove(vivos, i)
			continue
		end
		local d = if r then r.Position - s.pos else V(0, 0, 1)
		local plano = d * V(1, 0, 1)
		local dir = if plano.Magnitude > 0.5 then plano.Unit else V(0, 0, 1)
		s.v += V(0, -95 * dt, 0)
		local pie, hay = Fx.suelo(s.pos, 3, 7 + math.max(0, -s.v.Y * dt))
		-- Sin suelo cerca, sigue la altura del jugador: así también sirve en la torre.
		local piso = if hay then pie.Y else (if r then r.Position.Y - 3.2 else s.pos.Y - 1)
		if s.pos.Y + s.v.Y * dt <= piso and s.v.Y < 0 then
			s.pos = V(s.pos.X, piso, s.pos.Z)
			local sube = math.clamp(d.Y, 0, 14)
			s.v = dir * s.vel + V(0, 30 + sube * 2.4, 0)
			s.aplasta = 0.55
		end
		s.pos += s.v * dt
		s.aplasta += (1 - s.aplasta) * math.min(1, dt * 9)
		if Calidad.nivel > 1 then
			s.p.Size = s.base * V(2 - s.aplasta, s.aplasta, 2 - s.aplasta)
		end
		s.p.CFrame = CFrame.lookAt(s.pos, s.pos + dir) * CFrame.new(0, s.p.Size.Y / 2, 0)
		if r and h and not r.Anchored then
			local alto = r.Position.Y - 3 - s.pos.Y
			if plano.Magnitude < 3.6 * s.e + 1 and alto > 1.4 * s.e and alto < 4.6 * s.e and r.AssemblyLinearVelocity.Y < -6 then
				quitar(s, true)
				table.remove(vivos, i)
				r.AssemblyLinearVelocity = V(r.AssemblyLinearVelocity.X, 52, r.AssemblyLinearVelocity.Z)
			elseif d.Magnitude < 4.6 * s.e + 1.4 and ahora - s.golpe > 1.4 then
				s.golpe = ahora
				Fx.empujar(s.fuerza, s.pos)
				s.v = -dir * 16 + V(0, 22, 0)
			end
		end
	end
end)

return Rivales
