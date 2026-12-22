--!nonstrict
-- «Carrera al Cielo»: 250 metros subiendo entre islas flotantes. Pradera, molinos, tormenta y templo dorado.
-- Todo se mueve: nubes que se deshacen, discos que giran, barridos, ventiladores que empujan y plataformas viajeras.

local Fx = require(script.Parent:WaitForChild("Fx"))
local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Cine = require(script.Parent:WaitForChild("Cine"))
local Ruta = require(script.Parent:WaitForChild("Ruta"))
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material

local S = Ruta.heredar()
S.nombre = "cielo"
S.TOTAL, S.CONTROL, S.UNI = 250, 25, "m"
S.META = "¡LLEGASTE AL TEMPLO DEL CIELO!"
S.ORIGEN = V(3000, 0, -1700)
S.LARGO = 4.4
S.AGUA = 0
S.VEL = 19
S.ANCHO = 46
S.CAIDA = 24
S.RMETA = 17
local O = S.ORIGEN
S.ZONAS = {
	{ hasta = 75, nombre = "Islas de la Pradera", cielo = C(196, 230, 255), hora = 11, bruma = 1.4, aire = { tex = "petalo", tam = { 0.5, 0.6 }, transp = { 0.1, 0.1, 1 }, vida = { 3, 5 }, vel = { 1, 4 }, abre = 180, acel = V(2, -2, 0), rate = 10, giro = 120 } },
	{ hasta = 150, nombre = "Valle de los Molinos", cielo = C(255, 214, 190), hora = 16.8, bruma = 1.8, aire = { tex = "brillo", color = C(255, 236, 170), tam = { 0, 0.7, 0 }, vida = { 2, 4 }, vel = 2, abre = 180, rate = 12, luz = 1 } },
	{ hasta = 215, nombre = "Nubes de Tormenta", cielo = C(110, 110, 170), hora = 18.3, bruma = 2.4, aire = { tex = "gota", color = C(190, 210, 255), tam = { 0.5, 0.5 }, transp = { 0.3, 0.6 }, vida = { 0.8, 1.2 }, vel = { 20, 30 }, abre = 10, acel = V(4, -60, 0), rate = 60, dir = Enum.NormalId.Bottom } },
	{ hasta = 251, nombre = "Templo Dorado", cielo = C(255, 226, 170), hora = 7.4, bruma = 1.2, aire = { tex = "destello", color = { C(255, 236, 150), C(255, 255, 255) }, tam = { 0, 1, 0 }, vida = { 1.5, 3 }, vel = 2, abre = 180, rate = 24, luz = 1 } },
}

function S.lugar(p: number): Vector3
	return O + V(math.sin(p / 21) * 34 + math.sin(p / 9.5) * 7, 76 + p * 0.55 + math.sin(p / 13) * 1.6, -p * 4.4)
end

function S.nuevo(ctx: any)
	return Ruta.crear(S, ctx)
end

function S:construir()
	local azar = Random.new(5)
	-- Archipiélago muy abajo, para que se note la altura.
	self:terreno(128, -1408, -20, 44, function(x, z)
		local n = math.noise(x / 70, z / 70, 4.2) * 34 + math.noise(x / 24, z / 24, 9) * 8
		return -8 + math.max(-10, n)
	end, function(_, _, h)
		return if h < 3 then M.Sand elseif h > 20 then M.Rock elseif h > 9 then M.LeafyGrass else M.Grass
	end)

	local function isla(p: number, x: number, esc: number, props: any?): MeshPart
		local m = self:pon("islote", p, x, 0, p * 1.7, V(esc, math.min(1.2, esc), esc), props)
		self:solido(p, self:en(p, x, -1), V(21 * esc, 2, 21 * esc))
		return m
	end
	-- Una pieza entre dos pasos.
	local function tramo(tipo: string, p: number, l: number)
		local sec = self:sec(p)
		if tipo == "isla" then
			isla(p + l * 0.28, azar:NextNumber(-3, 3), 0.62)
			isla(p + l * 0.74, azar:NextNumber(-6, 6), 0.56)
			self:pon(if azar:NextNumber() < 0.5 then "flores" else "hongo", p + l * 0.28 + 1, 4, -0.1, p, 0.5, { CastShadow = false }, 2)
		elseif tipo == "nubes" then
			-- Nubes que se deshacen al pisarlas.
			for k = 0, 3 do
				local q = p + l * (0.14 + k * 0.245)
				local cf = self:en(q, (k % 2 * 2 - 1) * 3.2, -0.3)
				local m = Kit.malla("nubePiso", cf * CFrame.Angles(0, k * 2.1, 0), 0.72, { Material = M.SmoothPlastic, Color = C(255, 250, 255), CastShadow = true, Parent = sec })
				local base = self:solido(q, cf * CFrame.new(0, -0.6, 0), V(10.6, 1.8, 10.6))
				local pisada: number? = nil
				self:movil(q, function(t)
					if not pisada and self.piso == base then
						pisada = t
					end
					if pisada then
						local d = t - pisada
						if d < 0.95 then
							m.Transparency = d * 0.75
							m.CFrame = cf * CFrame.Angles(0, k * 2.1, 0) * Kit.centro("nubePiso", 0.72) * CFrame.new(math.sin(t * 50) * 0.18, 0, 0)
						elseif base.CanCollide then
							base.CanCollide = false
							m.Transparency = 1
							Kit.rafaga(cf.Position, { tex = "humo", n = 10, tam = { 3, 7 }, transp = { 0.3, 1 }, vida = 0.7, vel = 6, abre = 180 })
						elseif d > 3.2 then
							pisada = nil
							base.CanCollide = true
							m.Transparency = 0
							m.CFrame = cf * CFrame.Angles(0, k * 2.1, 0) * Kit.centro("nubePiso", 0.72)
						end
					end
				end)
			end
		elseif tipo == "disco" then
			-- Disco que gira y te lleva, con un brazo que barre.
			local q = p + l / 2
			local cf = self:en(q)
			local d = Kit.malla("disco", cf, 1.05, { CastShadow = true, Color = ({ C(255, 150, 190), C(140, 200, 255), C(255, 214, 110) })[azar:NextInteger(1, 3)], Parent = sec })
			local base = Kit.pieza({ Name = "Solido", Shape = Enum.PartType.Cylinder, Size = V(2, 20.6, 20.6), CFrame = cf * CFrame.new(0, -1, 0) * CFrame.Angles(0, 0, math.rad(90)), Transparency = 1, CastShadow = false, Parent = sec })
			local lado = if azar:NextNumber() < 0.5 then 1 else -1
			local c = CFrame.new(cf.Position)
			local relD, relB = c:ToObjectSpace(d.CFrame), c:ToObjectSpace(base.CFrame)
			self:plataforma(q, base, function(t)
				local g = c * CFrame.Angles(0, t * 0.8 * lado, 0)
				d.CFrame = g * relD
				return g * relB
			end)
			self:barra(q, cf, if self.dificil then 1.6 else 1.2, -lado)
		elseif tipo == "movil" then
			for k = 0, 1 do
				local q = p + l * (0.26 + k * 0.48)
				local cf = self:en(q, 0, -1)
				local base = self:solido(q, cf, V(12, 2, 11))
				local m = Kit.malla("gondola", cf * CFrame.new(0, 1, 0), V(1.35, 0.7, 1.3), { Color = if k == 0 then C(255, 170, 90) else C(150, 130, 255), CastShadow = true, Parent = sec })
				local rel = cf:ToObjectSpace(m.CFrame)
				self:plataforma(q, base, function(t)
					local n = cf * CFrame.new(math.sin(t * 1.1 + k * math.pi) * 8, 0, 0)
					m.CFrame = n * rel
					return n
				end)
			end
		elseif tipo == "barrido" then
			local q = p + l / 2
			isla(q, 0, 0.98)
			self:barra(q, self:en(q), 1.7, 1)
		elseif tipo == "ventilador" then
			-- Pasarela con un ventilador que empuja hacia el lado.
			local a, largo = self:tramo(p + 0.6, p + l - 0.6)
			local s = if azar:NextNumber() < 0.5 then 1 else -1
			Kit.pieza({ Name = "Piso", Size = V(9, 1.6, largo), CFrame = a * CFrame.new(0, -0.8, 0), Color = C(255, 244, 226), Material = M.WoodPlanks, Parent = sec })
			for k = -1, 1, 2 do
				Kit.humo({ Size = V(0.7, 0.9, largo), CFrame = a * CFrame.new(k * 4.6, 0, 0), Color = C(255, 160, 80), CastShadow = true, Parent = sec })
			end
			local q = p + l / 2
			local base = self:en(q, s * 17, 5)
			self:solido(q, base * CFrame.new(0, -6, 0), V(5, 1, 5)).Name = "Lado"
			Kit.malla("islote", base * CFrame.new(0, -5.4, 0), 0.4, { CastShadow = true, Parent = sec })
			local f = Kit.malla("ventilador", base * CFrame.Angles(0, s * math.pi / 2, 0), 1, { Color = C(110, 220, 255), Parent = sec })
			local c0 = CFrame.new(f.Position) * base.Rotation * CFrame.Angles(0, s * math.pi / 2, 0)
			local rel = c0:ToObjectSpace(f.CFrame)
			local soplo = Kit.humo({ Size = V(12, 9, 1), CFrame = base * CFrame.new(-s * 2, 0, 0) * CFrame.Angles(0, s * math.pi / 2, 0), Transparency = 1, Parent = sec })
			local e = Kit.emisor(soplo, { tex = "humo", color = C(230, 246, 255), tam = { 1.4, 4 }, transp = { 0.5, 1 }, vida = { 0.5, 0.8 }, vel = { 34, 46 }, abre = 6, rate = 26, dir = Enum.NormalId.Front })
			self:movil(q, function(t, dt, r)
				-- Sopla 1,6 s y descansa 1,4 s.
				local activo = (t + p) % 3 < 1.6
				e.Enabled = activo
				f.CFrame = c0 * CFrame.Angles(0, 0, (t * (if activo then 16 else 3)) % (math.pi * 2)) * rel
				if r and activo and not r.Anchored and not self:protegido() then
					local d = base:PointToObjectSpace(r.Position)
					if math.abs(d.Z) < 8 and math.abs(d.Y) < 9 and d.X * -s > 0 and d.X * -s < 30 then
						r.CFrame += base.RightVector * -s * 13 * dt
					end
				end
			end)
		elseif tipo == "molino" then
			-- Isla del molino: las aspas barren el paso.
			local q = p + l / 2
			isla(q, 0, 1)
			local x = if azar:NextNumber() < 0.5 then -11 else 11
			self:pon("islote", q, x * 1.5, 0, 2, V(0.6, 0.6, 0.6))
			self:solido(q, self:en(q, x * 1.5, -1), V(12.6, 2, 12.6)).Name = "Lado"
			self:pon("molino", q, x * 1.5, -0.4, if x > 0 then math.pi / 2 else -math.pi / 2, 0.92)
			local eje = self:en(q, x * 0.72, 9.6)
			local asp = Kit.malla("aspas", eje * CFrame.Angles(0, math.pi / 2, 0), 0.72, { CastShadow = true, Parent = sec })
			local c0 = eje * CFrame.Angles(0, math.pi / 2, 0)
			local rel = c0:ToObjectSpace(asp.CFrame)
			self:movil(q, function(t)
				asp.CFrame = c0 * CFrame.Angles(0, 0, t * 1.3) * rel
			end)
			self:pendulo(q, 0)
		elseif tipo == "salto" then
			for k = 0, 2 do
				local q = p + l * (0.18 + k * 0.32)
				isla(q, ({ -7, 7, -5 })[k + 1], 0.42)
			end
		end
	end

	-- Pradera, molinos, tormenta: cada 25 metros un islote grande de descanso.
	local RONDAS = {
		{ "isla", "nubes", "movil" }, { "salto", "barrido", "isla" }, { "disco", "nubes", "salto" },
		{ "molino", "ventilador", "isla" }, { "movil", "disco", "nubes" }, { "molino", "salto", "ventilador" },
		{ "nubes", "barrido", "movil" }, { "disco", "ventilador", "salto" }, { "barrido", "nubes", "disco" }, { "isla", "molino", "nubes" },
	}
	for k = 0, 9 do
		local p = k * 25
		self:pon("islote", p, 0, 0, k, 1.3)
		self:solido(p, self:en(p, 0, -1), V(26, 2, 25))
		Kit.malla("bandera", self:en(p, -9, 0), 0.95, { Color = Color3.fromHSV(k / 10, 0.65, 1), CastShadow = true, Parent = self:sec(p) })
		self:pon(if k < 3 then "cerezo" elseif k < 6 then "arbol" else "pinoNieve", p, 9, -0.3, k, 0.8, nil, 1)
		self:pon("flores", p, 6, 0, k * 2, 1, { CastShadow = false }, 3)
		self.dificil = k > 5
		for i, tipo in RONDAS[k + 1] do
			tramo(tipo, p + 3.2 + (i - 1) * 6.3, 6.3)
		end
	end

	-- Templo
	local f = self:en(250)
	Kit.malla("islote", f * CFrame.new(0, 0, -6), V(2.3, 1.6, 2.3), { CastShadow = true, Parent = self:sec(250) })
	self:solido(250, f * CFrame.new(0, -1, -6), V(48, 2, 46))
	Kit.malla("templo", f * CFrame.new(0, 0, -20) * CFrame.Angles(0, math.pi, 0), 1.1, { CastShadow = true, Parent = self:sec(250) })
	self:solido(250, f * CFrame.new(0, 8, -21), V(27, 16, 22))
	Kit.malla("arcoiris", f * CFrame.new(0, -4, -36), 1.7, { Parent = self:sec(250) })
	for _, s in { -1, 1 } do
		Kit.malla("antorcha", f * CFrame.new(s * 13, 0, -2), 1.1, { Parent = self:sec(250) })
		Kit.malla("cerezo", f * CFrame.new(s * 19, -0.3, -8), 1, { CastShadow = true, Parent = self:sec(250) })
	end
	local corona = Kit.malla("corona", f * CFrame.new(0, 34, -20), 1.8, { Parent = self:sec(250) })
	local c0 = corona.CFrame
	self:movil(250, function(t)
		corona.CFrame = c0 * CFrame.new(0, math.sin(t * 1.6), 0) * CFrame.Angles(0, t, 0)
	end)

	-- Decorado lejano: globos, islas con cascada, arcoíris y nubes.
	for k = 0, 24 do
		local p = k * 10 + 4
		local s = if k % 2 == 0 then 1 else -1
		if k % 3 == 0 then
			local g = self:pon("globoAire", p, s * azar:NextNumber(52, 84), azar:NextNumber(2, 26), k, azar:NextNumber(0.9, 1.4), { Color = Color3.fromHSV((k * 0.17) % 1, 0.6, 1) })
			local c = g.CFrame
			self:movil(p, function(t)
				g.CFrame = c * CFrame.new(0, math.sin(t * 0.6 + k) * 3, 0)
			end)
		elseif k % 3 == 1 then
			local x, y = s * azar:NextNumber(54, 90), azar:NextNumber(-14, 8)
			self:pon("islote", p, x, y, k, azar:NextNumber(1, 1.9), { CastShadow = false })
			self:pon(if k % 2 == 0 then "arbol" else "molino", p, x, y - 0.4, if s > 0 then -math.pi / 2 else math.pi / 2, 1, { CastShadow = false }, 2)
		end
		Calidad.adorno(Kit.malla("nube", self:en(p, -s * azar:NextNumber(60, 150), azar:NextNumber(-34, 20)), azar:NextNumber(2.4, 5), { Parent = self:sec(p), Color = if p > 150 and p < 215 then C(150, 146, 190) else Color3.new(1, 1, 1) }), if k % 2 == 0 then 1 else 2)
	end
	for _, p in { 40, 118 } do
		self:pon("arcoiris", p, 0, -10, 0, 3, { CastShadow = false }, 2)
	end
end

-- Brazo giratorio sobre una plataforma: se salta.
function S:barra(p: number, cf: CFrame, vel: number, lado: number)
	local m = Kit.malla("barrido", cf, 0.88, { CastShadow = true, Parent = self:sec(p) })
	local rel = cf:ToObjectSpace(m.CFrame)
	self:movil(p, function(t, _, r)
		local a = cf * CFrame.Angles(0, t * vel * lado, 0)
		m.CFrame = a * rel
		if r then
			local q = a:PointToObjectSpace(r.Position)
			if math.abs(q.X) < 10.4 and math.abs(q.Z) < 1.6 and q.Y < 5.2 and q.Y > -1 then
				self:golpe(a * V(q.X, 1, q.Z - math.sign(q.X) * lado * 4), 36, 0.7)
			end
		end
	end)
end

-- Bola con pinchos colgada que cruza el paso.
function S:pendulo(p: number, fase: number)
	local cf = self:en(p, 0, 22)
	local sec = self:sec(p)
	local bola = Kit.malla("mina", cf * CFrame.new(0, -18, 0), 0.62, { CastShadow = true, Parent = sec })
	local cuerda = Kit.humo({ Size = V(0.35, 18, 0.35), CFrame = cf, Color = C(110, 84, 60), Parent = sec })
	Kit.malla("nube", cf * CFrame.new(0, 1, 0), 0.6, { Parent = sec })
	self:movil(p, function(t, _, r)
		local a = cf * CFrame.Angles(0, 0, math.sin(t * 2 + fase) * 0.95)
		bola.CFrame = a * CFrame.new(0, -18, 0)
		cuerda.CFrame = a * CFrame.new(0, -9, 0)
		if r and (r.Position - bola.Position).Magnitude < 5 then
			self:golpe(bola.Position, 50, 0.6)
		end
	end)
end

function S:tic(dt: number)
	-- Relámpagos en la zona de tormenta.
	if self.zonaN == 3 then
		self.rayoT = (self.rayoT or 4) - dt
		if self.rayoT < 0 then
			self.rayoT = 5 + math.random() * 6
			Cine.destello(C(210, 220, 255), 0.35)
			Fx.sonido("trueno", nil, 0.7 + math.random() * 0.4)
		end
	end
end

return S
