--!nonstrict
-- Efectos con duración sobre el jugador. Sirven en cualquier mapa. Si se repiten, el tiempo se suma.
local RunService = game:GetService("RunService")
local Players = game:GetService("Players")
local Workspace = game:GetService("Workspace")
local Lighting = game:GetService("Lighting")

local Kit = require(script.Parent:WaitForChild("Kit"))
local Fx = require(script.Parent:WaitForChild("Fx"))
local Cine = require(script.Parent:WaitForChild("Cine"))
local Rivales = require(script.Parent:WaitForChild("Rivales"))
local V, C = Vector3.new, Color3.fromRGB

-- vel: velocidad base; cada juego puede poner la suya.
local Efectos = { vel = 16 }
local fin: { [string]: number } = {}
local antes: { [string]: boolean } = {}
local SALTO, GRAV = 7.2, 196.2
local DURAN = { turbo = 1, lento = 1, supersalto = 1, gravedad = 1, congelar = 1, invertir = 1, niebla = 1, temblor = 1, ventisca = 1, aura = 1, gigante = 1, mini = 1, baile = 1, ilusion = 1 }

local function activo(k: string): boolean
	return (fin[k] or 0) > os.clock()
end
Efectos.activo = activo

local controles, original = nil, nil
task.spawn(function()
	pcall(function()
		local m = Players.LocalPlayer:WaitForChild("PlayerScripts"):WaitForChild("PlayerModule", 20)
		if m then
			controles = require(m):GetControls()
			original = controles.moveFunction
		end
	end)
end)

-- Lo que se ve pegado al jugador mientras dura cada efecto.
local pegados: { [string]: any } = {}
local function soltar(k: string)
	for _, o in pegados[k] or {} do
		if o:IsA("ParticleEmitter") then
			o.Enabled = false
			task.delay(1.5, o.Destroy, o)
		else
			o:Destroy()
		end
	end
	pegados[k] = nil
end
local function em(k: string, r: BasePart, o: any)
	pegados[k] = pegados[k] or {}
	table.insert(pegados[k], Kit.emisor(r, o))
end
local ENTRA = {
	turbo = function(r)
		em("turbo", r, { tex = "destello", color = { C(255, 246, 150), C(255, 170, 40) }, tam = { 1.4, 0 }, vida = { 0.3, 0.6 }, rate = 34, vel = 3, abre = 180, luz = 1 })
	end,
	lento = function(r)
		em("lento", r, { tex = "humo", color = C(120, 200, 110), tam = { 0.8, 2 }, transp = { 0.4, 1 }, vida = 0.9, rate = 12, vel = 1.5, abre = 180 })
	end,
	supersalto = function(r)
		em("supersalto", r, { tex = "aro", color = C(120, 255, 190), tam = { 1, 4 }, transp = { 0.2, 1 }, vida = 0.6, rate = 4, luz = 1, orient = Enum.ParticleOrientation.VelocityPerpendicular, vel = 0.1, acel = V(0, -6, 0) })
	end,
	congelar = function(r)
		Fx.sonido("hielo")
		local h = Fx.malla("hielo", r.CFrame * CFrame.new(0, -4.6, 0), 1, { Material = Enum.Material.Glass, Transparency = 0.35, Name = "Bloque" })
		pegados.congelar = { h }
		Kit.rafaga(r.Position, { tex = "copo", n = 24, tam = { 1.4, 0.4 }, vida = { 0.6, 1.2 }, vel = { 8, 18 }, abre = 180, arrastre = 2, giro = 120, luz = 0.6 })
	end,
	aura = function(r)
		Fx.sonido("carga")
		Cine.destello(C(255, 226, 120), 0.4)
		Cine.sacudir(0.9)
		Fx.plano("aro", r.CFrame * CFrame.new(0, -2.8, 0), 4, 34, C(255, 220, 90), 0.7)
		local a = Fx.malla("aura", r.CFrame, 0.9, { Material = Enum.Material.Neon, Color = C(255, 206, 60), Transparency = 0.45, Name = "Aura" })
		local b = Fx.malla("aura", r.CFrame, 0.72, { Material = Enum.Material.Neon, Color = C(255, 250, 200), Transparency = 0.6, Name = "Aura" })
		pegados.aura = { a, b }
		em("aura", r, { tex = "llama", color = Color3.new(1, 1, 1), tam = { 2.6, 0.5 }, transp = { 0.35, 1 }, vida = { 0.4, 0.7 }, rate = 30, vel = { 9, 16 }, abre = 14, luz = 0.8, rot = 0 })
		em("aura", r, { tex = "destello", color = { Color3.new(1, 1, 1), C(255, 214, 70) }, tam = { 0.9, 0 }, vida = { 0.6, 1.1 }, rate = 20, vel = { 8, 16 }, abre = 60, luz = 1 })
	end,
	ventisca = function(r)
		Fx.sonido("viento", 8)
		Fx.cieloMomento(C(226, 240, 255), 12, 6, math.max(1, fin.ventisca - os.clock()))
	end,
	ilusion = function()
		local s = math.max(1, fin.ilusion - os.clock())
		Fx.sonido("vacio", 3)
		Cine.tenir(C(255, 96, 110), -0.35, 0.35, s, true)
		Cine.oscurecer(C(70, 0, 20), 0.8, s)
	end,
	gigante = function(r)
		Fx.sonido("magia", 2, 0.7)
		Kit.rafaga(r.Position, { tex = "humo", n = 16, tam = { 2, 6 }, transp = { 0.1, 1 }, vida = 0.8, vel = 16, abre = 180, arrastre = 3 })
	end,
	mini = function(r)
		Fx.sonido("magia", 2, 1.5)
		Kit.rafaga(r.Position, { tex = "humo", n = 10, color = C(210, 180, 255), tam = { 1, 3 }, transp = { 0.1, 1 }, vida = 0.6, vel = 10, abre = 180, arrastre = 3 })
	end,
	baile = function(r)
		local c = r.Parent
		local ani = c and c:FindFirstChild("Animate")
		local pide = ani and ani:FindFirstChild("PlayEmote")
		if pide and pide:IsA("BindableFunction") then
			task.spawn(pcall, pide.Invoke, pide, ({ "dance", "dance2", "dance3" })[math.random(3)])
		end
		em("baile", r, { tex = "destello", color = { C(255, 90, 200), C(90, 220, 255) }, tam = { 1.6, 0 }, vida = 1, rate = 24, vel = { 6, 12 }, abre = 180, luz = 1 })
	end,
}

local escala = 1
local function tamano(k: number)
	if k == escala then
		return
	end
	local c = Players.LocalPlayer.Character
	if c and c:FindFirstChild("HumanoidRootPart") then
		local r = c.HumanoidRootPart
		local pies = r.Position.Y - r.Size.Y * 1.5
		local ok = pcall(c.ScaleTo, c, k)
		if ok then
			escala = k
			r.CFrame += V(0, math.max(0, (k - 1) * 3), 0)
			local _ = pies
		end
	end
end
Players.LocalPlayer.CharacterAdded:Connect(function()
	escala = 1
	table.clear(pegados)
end)

local nieve = nil
RunService:BindToRenderStep("LiveTokEfectos", Enum.RenderPriority.Camera.Value + 1, function()
	local r, h = Fx.raiz()
	for k in DURAN do
		local hay = activo(k)
		if hay and not antes[k] and r then
			antes[k] = true
			if ENTRA[k] then
				ENTRA[k](r)
			end
		elseif not hay and antes[k] then
			antes[k] = nil
			soltar(k)
		end
	end
	if h then
		local v = Efectos.vel
		if activo("turbo") then
			v *= 1.9
		end
		if activo("aura") then
			v *= 1.6
		end
		if activo("lento") then
			v *= 0.45
		end
		if activo("ventisca") then
			v *= 0.62
		end
		if activo("gigante") then
			v *= 1.35
		end
		local s = SALTO
		if activo("supersalto") then
			s *= 3
		elseif activo("aura") then
			s *= 2
		elseif activo("gigante") then
			s *= 1.7
		end
		if activo("congelar") or activo("baile") then
			v, s = 0, 0
		end
		if h.WalkSpeed ~= v then
			h.WalkSpeed = v
		end
		if h.UseJumpPower then
			h.UseJumpPower = false
		end
		if h.JumpHeight ~= s then
			h.JumpHeight = s
		end
		tamano(if activo("gigante") then 2.3 elseif activo("mini") then 0.45 else 1)
	end
	-- La gravedad y el salto se compensan solos: con menos gravedad se flota más.
	local g = if activo("gravedad") then GRAV * 0.28 else GRAV
	if Workspace.Gravity ~= g then
		Workspace.Gravity = g
	end
	if controles and original then
		if activo("invertir") or activo("ilusion") then
			controles.moveFunction = function(j, dir, rel)
				original(j, -dir, rel)
			end
		elseif controles.moveFunction ~= original then
			controles.moveFunction = original
		end
	end
	-- Con «Atmosphere» Roblox ignora la niebla clásica, así que se quita mientras dura.
	local a = Fx.atmosfera
	if a then
		local niebla, vent = activo("niebla"), activo("ventisca")
		if niebla or vent then
			a.Parent = nil
			Lighting.FogColor = if niebla then C(205, 208, 225) else C(232, 242, 255)
			Lighting.FogStart = if niebla then 4 else 12
			Lighting.FogEnd = if niebla then 38 else 95
		elseif not a.Parent then
			a.Parent = Lighting
			Lighting.FogStart = 0
			Lighting.FogEnd = 100000
		end
	end
	if activo("temblor") then
		Cine.sacudir(0.85)
	end
	if r then
		local t = os.clock()
		if pegados.aura then
			for i, p in pegados.aura do
				if p:IsA("BasePart") then
					local base = if i == 1 then 0.9 else 0.72
					local y = 1 + math.sin(t * 26 + i * 2) * 0.09
					p.Size = V(8.3, 11.6 * y, 8.4) * base * escala
					p.CFrame = CFrame.new(r.Position + V(0, p.Size.Y / 2 - 3.2 * escala, 0)) * CFrame.Angles(0, t * 5 * (if i == 1 then 1 else -1), 0)
				end
			end
		end
		if pegados.congelar then
			for _, p in pegados.congelar do
				p.CFrame = CFrame.new(r.Position + V(0, 0.6, 0))
			end
		end
		-- Nieve de lado y viento que arrastra
		if activo("ventisca") then
			if not nieve then
				nieve = Fx.pieza({ Size = V(46, 26, 1), Transparency = 1, Name = "Nieve", Parent = Workspace })
				Kit.emisor(nieve, { tex = "copo", tam = { 0.7, 0.9 }, transp = { 0.1, 0.1, 1 }, vida = { 0.9, 1.4 }, vel = { 44, 62 }, abre = 8, rate = 170, luz = 0.5, giro = 200, dir = Enum.NormalId.Front })
				Kit.emisor(nieve, { tex = "polvo", tam = { 8, 14 }, transp = { 0.75, 0.6, 1 }, vida = { 1, 1.5 }, vel = { 40, 55 }, abre = 8, rate = 14, giro = 30, dir = Enum.NormalId.Front })
			end
			local cam = Workspace.CurrentCamera.CFrame
			local de = r.Position - cam.RightVector * 34 + V(0, 6, 0)
			nieve.CFrame = CFrame.lookAt(de, de + cam.RightVector)
			if not r.Anchored and h then
				r.AssemblyLinearVelocity += cam.RightVector * V(1, 0, 1) * (0.5 + math.sin(t * 2) * 0.4)
			end
		elseif nieve then
			nieve:Destroy()
			nieve = nil
		end
	end
end)

-- Devuelve true si conoce la acción.
function Efectos.accion(ev: any): boolean
	if DURAN[ev.a] then
		fin[ev.a] = math.min(math.max(fin[ev.a] or 0, os.clock()) + ev.n, os.clock() + 120)
		if ev.a == "temblor" then
			Fx.sonido("terremoto", ev.n)
			local r = Fx.raiz()
			if r then
				for i = 1, 3 do
					local p = Fx.suelo(r.Position + V(math.random(-16, 16), 0, math.random(-16, 16)))
					Fx.plano("grieta", CFrame.new(p + V(0, 0.2, 0)) * CFrame.Angles(0, math.random() * 6, 0), 8, 26, C(46, 30, 40), math.min(8, ev.n + 1))
				end
			end
		end
		return true
	elseif ev.a == "empujon" then
		local r = Fx.raiz()
		if r then
			Fx.plano("onda", r.CFrame, 3, 22, C(255, 255, 255), 0.4)
		end
		Cine.sacudir(0.7)
		Fx.empujar(34)
		return true
	elseif ev.a == "lluvia" then
		Fx.lluvia(ev.n)
		return true
	elseif ev.a == "fuegos" then
		Fx.fuegos(ev.n)
		return true
	elseif ev.a == "tnt" then
		Fx.tnt(function(p)
			Fx.empujar(26, p)
		end)
		return true
	elseif ev.a == "rival" then
		for _ = 1, ev.n do
			Rivales.nuevo({ nombre = ev.by, vida = 16 })
		end
		return true
	elseif ev.a == "confeti" then
		local r = Fx.raiz()
		if r then
			Fx.confeti(r.Position, 90)
		end
		return true
	end
	return false
end

-- Lista de efectos activos y segundos que quedan (para la interfaz).
function Efectos.activos(): { [string]: number }
	local r = {}
	for k, t in fin do
		if t > os.clock() then
			r[k] = math.ceil(t - os.clock())
		end
	end
	return r
end

function Efectos.limpiar()
	Efectos.vel = 16
	table.clear(fin)
	Rivales.limpiar()
	Cine.limpiar()
end

return Efectos
