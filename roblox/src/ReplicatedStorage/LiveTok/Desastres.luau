--!nonstrict
-- Desastres naturales. Funcionan en cualquier mapa: siempre apuntan al jugador y avisan antes de golpear.
local RunService = game:GetService("RunService")
local Workspace = game:GetService("Workspace")
local Debris = game:GetService("Debris")

local Kit = require(script.Parent:WaitForChild("Kit"))
local Fx = require(script.Parent:WaitForChild("Fx"))
local Cine = require(script.Parent:WaitForChild("Cine"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material

local D = {}

-- Repite `f(t, dt)` cada cuadro durante `dura` segundos, o hasta que se salga del mapa.
local function durante(dura: number, f: (number, number) -> ()): boolean
	local g, t0 = Fx.partida, os.clock()
	while os.clock() - t0 < dura do
		local dt = RunService.Heartbeat:Wait()
		if g ~= Fx.partida then
			return false
		end
		f(os.clock() - t0, dt)
	end
	return true
end
local function lado(d: number): Vector3
	local a = math.random() * math.pi * 2
	return V(math.cos(a) * d, 0, math.sin(a) * d)
end

function D.tornado(ev: any)
	local r = Fx.raiz()
	if not r then
		return
	end
	Fx.cieloMomento(C(168, 176, 186), 15, 4, ev.n + 1)
	local viento = Fx.sonido("viento", ev.n)
	local pos = Fx.suelo(r.Position + lado(48), 40, 140)
	local ANILLOS = if Calidad.nivel == 1 then 8 else 13
	local aros, restos = {}, {}
	for k = 1, ANILLOS do
		local u = k / ANILLOS
		aros[k] = Fx.malla("anillo", CFrame.new(pos), V(0.35 + u * u * 2.6, 2.4 + u * 3, 0.35 + u * u * 2.6), { Color = C(196, 202, 220):Lerp(C(120, 126, 146), u), Transparency = 0.42 })
	end
	for k, nombre in { "barril", "valla", "roca", "arbusto", "banco", "letrero", "casa" } do
		if k <= 3 + Calidad.nivel * 1.4 then
			local e = ({ 1, 1, 0.5, 0.8, 0.8, 0.28, 0.5 })[k]
			restos[k] = { p = Fx.malla(nombre, CFrame.new(pos), e), r = 6 + k * 1.7, y = 5 + k * 4.4, v = 4.6 - k * 0.3 }
		end
	end
	local pie = Fx.pieza({ Size = V(8, 1, 8), Position = pos, Transparency = 1 })
	local tronco = Fx.pieza({ Size = V(10, 44, 10), Position = pos, Transparency = 1 })
	Kit.emisor(pie, { tex = "polvo", color = C(200, 180, 150), tam = { 5, 14 }, transp = { 0.3, 0.5, 1 }, vida = { 1, 1.7 }, vel = { 8, 20 }, abre = 80, rate = 34, giro = 120 })
	Kit.emisor(tronco, { tex = "humo", color = { C(214, 218, 230), C(150, 156, 172) }, tam = { 4, 10 }, transp = { 0.65, 0.6, 1 }, vida = { 0.7, 1.2 }, vel = { 10, 18 }, abre = 20, rate = 40, giro = 200 })
	local ultimo = 0
	durante(ev.n, function(t, dt)
		local q = Fx.raiz()
		if q then
			local d = (q.Position - pos) * V(1, 0, 1)
			local avanza = if d.Magnitude > 3 then d.Unit else V()
			pos += (avanza * 11 + V(math.sin(t * 1.3) * 9, 0, math.cos(t * 1.7) * 9)) * dt
			local s = Fx.suelo(V(pos.X, q.Position.Y, pos.Z), 26, 90)
			pos = V(pos.X, pos.Y + (s.Y - pos.Y) * math.min(1, dt * 4), pos.Z)
			if Fx.alTocar then
				Fx.alTocar(pos, 9)
			end
			if d.Magnitude < 26 and not q.Anchored then
				-- Absorbe y hace girar; muy cerca, te lanza por los aires.
				local tang = V(-d.Z, 0, d.X).Unit
				q.AssemblyLinearVelocity += (tang * 40 - avanza * 46) * dt * (1 - d.Magnitude / 30)
				if d.Magnitude < 7 and t - ultimo > 1.6 then
					ultimo = t
					Fx.empujar(34, pos, 1.7)
					Cine.sacudir(1)
				end
				Cine.sacudir(0.35)
			end
		end
		local ent = math.min(1, t * 1.5) * math.min(1, (ev.n - t) * 1.5)
		for k, a in aros do
			local u = k / ANILLOS
			a.CFrame = CFrame.new(pos + V(math.sin(t * 3 + u * 4) * u * 4.5, u * 46 * ent, math.cos(t * 2.6 + u * 4) * u * 4.5)) * CFrame.Angles(math.sin(t * 5 + k) * 0.13, t * (13 - u * 7), math.cos(t * 4 + k) * 0.13)
		end
		for k, o in restos do
			local w = t * o.v + k
			o.p.CFrame = CFrame.new(pos + V(math.cos(w) * o.r, o.y * ent + math.sin(t * 3 + k) * 2, math.sin(w) * o.r)) * CFrame.Angles(t * 3 + k, t * 4, k)
		end
		pie.Position = pos + V(0, 1, 0)
		tronco.Position = pos + V(0, 22, 0)
	end)
	for _, o in { pie, tronco } do
		for _, e in o:GetChildren() do
			e.Enabled = false
		end
		Debris:AddItem(o, 1.5)
	end
	for _, a in aros do
		a:Destroy()
	end
	for _, o in restos do
		o.p.Anchored = false
		o.p.CanCollide = true
		o.p.AssemblyLinearVelocity = lado(30) + V(0, 20, 0)
		Debris:AddItem(o.p, 3)
	end
	if viento and viento.Parent then
		viento:Destroy()
	end
end

-- dir: de dónde viene (opcional). alSalvarse: función del mapa para saber si estás a salvo (altura).
function D.tsunami(ev: any, mapa: any)
	local r = Fx.raiz()
	if not r then
		return
	end
	Fx.cieloMomento(C(120, 170, 205), 16, 3, 8)
	Fx.sonido("alarma", 3)
	Cine.sacudir(0.6)
	local dir = -lado(1).Unit
	local der = dir:Cross(V(0, 1, 0))
	local suelo = if mapa and mapa.nivelMar then mapa.nivelMar else Fx.suelo(r.Position).Y - 6
	local centro = r.Position
	local E = 3.1
	local olas = {}
	local n = if Calidad.nivel == 1 then 3 else 4
	for i = -n, n do
		local o = Fx.malla("ola", CFrame.new(), E, { Material = M.SmoothPlastic, Transparency = 0.06 })
		olas[i] = o
		if i % 2 == 0 then
			Kit.emisor(o, { tex = "gota", color = C(228, 246, 255), tam = { 3, 1 }, vida = { 0.6, 1.1 }, vel = { 20, 44 }, abre = 60, acel = V(0, -60, 0), rate = 45 })
			Kit.emisor(o, { tex = "humo", color = C(240, 250, 255), tam = { 6, 15 }, transp = { 0.3, 1 }, vida = { 0.8, 1.4 }, vel = 8, abre = 90, rate = 10 })
		end
	end
	local agua = Fx.sonido("agua", 7)
	local barrido = false
	durante(6.4, function(t)
		local avance = -230 + t * 68
		local y = suelo - 14 * math.max(0, 1 - t) - 30 * math.max(0, t - 5.2)
		for i, o in olas do
			local p = centro + dir * avance + der * (i * 14.2 * E * 0.98)
			local base = V(p.X, y + math.sin(t * 3 + i) * 1.2, p.Z)
			-- La cresta del modelo mira hacia -Z: la ola avanza de frente.
			o.CFrame = CFrame.lookAt(base, base + dir) * Kit.centro("ola", E)
		end
		if mapa and mapa.ola then
			mapa:ola(centro, dir, avance)
		end
		local q = Fx.raiz()
		if q then
			local d = (q.Position - centro):Dot(dir) - avance
			if math.abs(d) < 60 then
				Cine.sacudir(0.7)
			end
			if not barrido and d < 12 and d > -16 and q.Position.Y < suelo + 27 then
				barrido = true
				Fx.empujar(62, q.Position - dir * 4, 0.75)
				Cine.destello(C(120, 200, 255), 0.4)
				Cine.oscurecer(C(20, 90, 170), 0.7, 1.4)
			end
		end
	end)
	for _, o in olas do
		o:Destroy()
	end
	if agua and agua.Parent then
		agua:Destroy()
	end
end

-- Una roca ardiendo que cae con aviso.
local function bomba(desde: Vector3, hasta: Vector3, dura: number, esc: number, alto: number)
	Fx.diana(hasta, esc * 6, dura)
	local g = Fx.partida
	task.spawn(function()
		local p = Fx.malla("meteorito", CFrame.new(desde), esc)
		Kit.emisor(p, { tex = "llama", tam = { esc * 5, esc }, vida = { 0.35, 0.6 }, vel = 2, abre = 180, rate = 45, luz = 0.8, giro = 90 })
		Kit.emisor(p, { tex = "humo", color = { C(255, 150, 70), C(80, 70, 84) }, tam = { esc * 3, esc * 7 }, transp = { 0.2, 1 }, vida = { 0.8, 1.3 }, vel = 1, rate = 24, giro = 40 })
		local t0 = os.clock()
		while os.clock() - t0 < dura and g == Fx.partida do
			local k = (os.clock() - t0) / dura
			p.CFrame = CFrame.new(desde:Lerp(hasta, k) + V(0, math.sin(k * math.pi) * alto, 0)) * CFrame.Angles(k * 9, k * 7, 0)
			RunService.RenderStepped:Wait()
		end
		for _, e in p:GetChildren() do
			if e:IsA("ParticleEmitter") then
				e.Enabled = false
			end
		end
		p.Transparency = 1
		Debris:AddItem(p, 1.3)
		if g == Fx.partida then
			Fx.impacto(hasta, esc * 7, C(255, 130, 45), 30, if math.random() < 0.5 then "explosion" else "explosion2")
		end
	end)
end

function D.meteoritos(ev: any)
	Fx.cieloMomento(C(255, 150, 90), 18.1, 3, ev.n * 0.45 + 2)
	local g = Fx.partida
	for i = 1, ev.n do
		local r = Fx.raiz()
		if g ~= Fx.partida then
			return
		end
		if r then
			local s = Fx.suelo(r.Position + (if i % 3 == 1 then lado(math.random(0, 4)) else lado(math.random(8, 24))), 10, 70)
			bomba(s + V(math.random(-60, 60), 130, math.random(-60, 60)), s, 1.35, 0.8 + math.random() * 0.8, 0)
		end
		task.wait(0.45)
	end
end

function D.volcan(ev: any, mapa: any)
	local r = Fx.raiz()
	if not r then
		return
	end
	Fx.cieloMomento(C(255, 110, 60), 18.2, 4, ev.n + 1)
	Fx.sonido("terremoto", 4)
	Cine.sacudir(1.1)
	local boca, propio = nil, nil
	if mapa and mapa.volcan then
		boca = mapa.volcan
	else
		-- En los demás mapas el volcán brota cerca del jugador.
		local b = r.Position + lado(95) - V(0, 50, 0)
		propio = Fx.malla("volcan", CFrame.new(b - V(0, 50, 0)), 2.6)
		Fx.tween(propio, 1.4, { Position = propio.Position + V(0, 50, 0) }, Enum.EasingStyle.Back)
		boca = b + V(0, 44, 0)
		task.wait(1.2)
	end
	local g = Fx.partida
	local at = Fx.pieza({ Size = V(5, 1, 5), Position = boca, Transparency = 1 })
	Kit.emisor(at, { tex = "brillo", color = { C(255, 240, 140), C(255, 96, 24) }, tam = { 5, 1 }, vida = { 1.2, 2.4 }, vel = { 40, 74 }, abre = 24, acel = V(0, -46, 0), rate = 90, luz = 1, brillo = 2 })
	Kit.emisor(at, { tex = "humo", color = { C(255, 130, 60), C(70, 58, 72), C(46, 40, 52) }, tam = { 7, 22, 34 }, transp = { 0.1, 0.3, 1 }, vida = { 3, 4.5 }, vel = { 24, 36 }, abre = 16, rate = 14, giro = 30 })
	Fx.luz(boca + V(0, 6, 0), C(255, 130, 50), 60, ev.n)
	local t0 = os.clock()
	while os.clock() - t0 < ev.n and g == Fx.partida do
		local q = Fx.raiz()
		if q then
			local cerca = math.random() < 0.4
			bomba(boca, Fx.suelo(q.Position + lado(if cerca then math.random(0, 5) else math.random(8, 26)), 12, 70), 1.9, 0.6 + math.random() * 0.6, 60)
		end
		Cine.sacudir(0.45)
		task.wait(0.75)
	end
	for _, e in at:GetChildren() do
		if e:IsA("ParticleEmitter") then
			e.Enabled = false
		end
	end
	Debris:AddItem(at, 5)
	if propio and propio.Parent then
		task.wait(1.5)
		Fx.tween(propio, 1.5, { Position = propio.Position - V(0, 60, 0) }, Enum.EasingStyle.Quad, Enum.EasingDirection.In)
		Debris:AddItem(propio, 1.6)
	end
end

function D.tormenta(ev: any)
	local dura = ev.n * 0.75 + 1.5
	Fx.cieloMomento(C(70, 76, 104), 20.5, 2.6, dura)
	local nube = Fx.pieza({ Size = V(70, 1, 70), Transparency = 1 })
	Kit.emisor(nube, { tex = "gota", color = C(190, 220, 255), tam = { 1.8, 1.8 }, transp = 0.35, vida = 0.7, vel = { 95, 110 }, rate = 260, dir = Enum.NormalId.Bottom, rot = 0, orient = Enum.ParticleOrientation.FacingCameraWorldUp })
	local nubes = {}
	for i = 1, 3 + Calidad.nivel do
		nubes[i] = { p = Fx.malla("nube", CFrame.new(), 2.6 + math.random(), { Color = C(96, 100, 128) }), c = lado(math.random(5, 34)) + V(0, 42 + math.random(0, 8), 0) }
	end
	local g = Fx.partida
	local cx = RunService.RenderStepped:Connect(function()
		local r = Fx.raiz()
		if r then
			nube.Position = r.Position + V(0, 34, 0)
			for _, n in nubes do
				n.p.Position = r.Position + n.c
			end
		end
	end)
	task.wait(0.8)
	for i = 1, ev.n do
		local r = Fx.raiz()
		if g ~= Fx.partida then
			break
		end
		if r then
			local s = Fx.suelo(r.Position + (if i % 2 == 1 then lado(math.random(0, 3)) else lado(math.random(9, 22))), 12, 70)
			Fx.diana(s, 6, 0.7, C(255, 236, 110))
			task.delay(0.7, function()
				if g ~= Fx.partida then
					return
				end
				for k = 0, 1 do
					local p = Fx.malla("rayo", CFrame.new(s + V(0, 5 + k * 17, 0)) * CFrame.Angles(0, math.random() * 6, 0), V(1.7, 1.25, 1.7), { Material = M.Neon })
					Fx.tween(p, 0.35, { Transparency = 1 }, Enum.EasingStyle.Quad, Enum.EasingDirection.In)
					Debris:AddItem(p, 0.36)
				end
				Kit.rafaga(s + V(0, 2, 0), { tex = "electrico", n = 8, color = C(255, 246, 170), tam = { 7, 9 }, vida = { 0.15, 0.3 }, luz = 1, brillo = 3 })
				Cine.destello(C(235, 240, 255), 0.22)
				Fx.impacto(s, 5.5, C(255, 236, 120), 27, if math.random() < 0.5 then "trueno" else "trueno2")
			end)
		end
		task.wait(0.75)
	end
	task.wait(0.8)
	cx:Disconnect()
	nube:Destroy()
	for _, n in nubes do
		if n.p.Parent then
			Fx.tween(n.p, 0.6, { Transparency = 1 })
			Debris:AddItem(n.p, 0.7)
		end
	end
end

local NOMBRES = { tornado = true, tsunami = true, meteoritos = true, volcan = true, tormenta = true }
function D.accion(ev: any, mapa: any): boolean
	if not NOMBRES[ev.a] then
		return false
	end
	task.spawn(D[ev.a], ev, mapa)
	return true
end

return D
