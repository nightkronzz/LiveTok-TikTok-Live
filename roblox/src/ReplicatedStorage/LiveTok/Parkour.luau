--!nonstrict
-- «Parkour»: 150 plataformas por las azoteas de la ciudad. Amanecer, obra, atardecer y noche de neón.
-- El recorrido se arma una sola vez (siempre igual) y lugar(p) es el centro de la plataforma p.
local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Ruta = require(script.Parent:WaitForChild("Ruta"))
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material

local P = Ruta.heredar()
P.nombre = "parkour"
P.TOTAL, P.CONTROL, P.UNI = 150, 15, "plataformas"
P.META = "¡CORONASTE LA CIUDAD!"
P.ORIGEN = V(-3000, 0, -1700)
P.LARGO = 14.4
P.AGUA = 2
P.VEL = 19
P.SEC = 6
P.VENTANA = 6
P.ANCHO = 34
P.CAIDA = 24
P.RMETA = 15
local O = P.ORIGEN
P.ZONAS = {
	{ hasta = 45, nombre = "Azoteas al Amanecer", cielo = C(255, 226, 196), hora = 7.6, bruma = 1.6, aire = { tex = "brillo", color = C(255, 240, 200), tam = { 0, 0.5, 0 }, vida = { 2, 4 }, vel = 2, abre = 180, rate = 8, luz = 1 } },
	{ hasta = 90, nombre = "Zona de Obras", cielo = C(190, 222, 255), hora = 12.5, bruma = 1.4, aire = { tex = "polvo", color = C(255, 226, 180), tam = { 2, 5 }, transp = { 1, 0.88, 1 }, vida = { 2, 4 }, vel = { 2, 6 }, abre = 180, rate = 6, giro = 30 } },
	{ hasta = 120, nombre = "Rascacielos", cielo = C(255, 164, 130), hora = 17.7, bruma = 1.8, aire = { tex = "petalo", tam = { 0.5, 0.5 }, transp = { 0.1, 0.1, 1 }, vida = { 3, 5 }, vel = { 1, 4 }, abre = 180, acel = V(3, -2, 0), rate = 8, giro = 120 } },
	{ hasta = 151, nombre = "Noche de Neón", cielo = C(120, 90, 220), hora = 0.2, bruma = 1, aire = { tex = "destello", color = { C(120, 240, 255), C(255, 110, 230) }, tam = { 0, 0.8, 0 }, vida = { 1, 2.4 }, vel = 2, abre = 180, rate = 20, luz = 1 } },
}

-- ───── Trazado: tipo, tamaño y centro de cada plataforma
local PASTEL = { C(255, 214, 196), C(200, 224, 255), C(255, 240, 200), C(214, 240, 214), C(232, 214, 255), C(255, 220, 232) }
-- nombre = medio largo (hacia delante)
local LARGO = { azotea = 10.3, mini = 6.2, viga = 10, andamio = 4.4, gondola = 4.6, tuberia = 9, cartel = 5 }
local PATRON = {
	{ "azotea", "mini", "azotea", "tuberia", "azotea", "mini", "mini" },
	{ "azotea", "viga", "andamio", "andamio", "viga", "mini", "gondola" },
	{ "azotea", "gondola", "mini", "cartel", "azotea", "tuberia", "cartel" },
	{ "azotea", "cartel", "mini", "gondola", "mini", "viga", "cartel" },
}
local PUNTOS: { any } = {}
do
	local azar = Random.new(12)
	local pos, giro = V(0, 92, 0), 0
	local previo = 0
	for p = 0, 151 do
		local z = if p < 45 then 1 elseif p < 90 then 2 elseif p < 120 then 3 else 4
		local tipo = if p % 15 == 0 or p >= 150 then "azotea" else PATRON[z][p % 7 + 1]
		local l = LARGO[tipo]
		if p > 0 then
			local hueco = if p > 150 then 0 else azar:NextNumber(3.4, 5.4) + z * 0.35
			giro = math.clamp(giro + azar:NextNumber(-0.3, 0.3), -0.55, 0.55)
			if math.abs(pos.X) > 70 then
				giro = -0.3 * math.sign(pos.X)
			end
			-- Sube poco (se salta) y a veces baja para no perder el ritmo.
			local alto = if p % 15 == 0 then 1.6 else azar:NextNumber(-1.8, 3.1)
			local d = previo + hueco + l
			pos += V(math.sin(giro) * d, alto, -math.cos(giro) * d)
		end
		previo = l
		PUNTOS[p] = { pos = pos, tipo = tipo, giro = giro, zona = z }
	end
end
function P.lugar(p: number): Vector3
	p = math.clamp(p, 0, 151)
	local i = math.min(150, math.floor(p))
	return O + PUNTOS[i].pos:Lerp(PUNTOS[i + 1].pos, p - i)
end

function P.nuevo(ctx: any)
	return Ruta.crear(P, ctx)
end

function P:construir()
	local azar = Random.new(3)
	-- La calle: avenida con agua a los lados, muy abajo.
	self:terreno(128, -2560, -16, 24, function(x, z)
		local c = P.lugar(math.clamp(-z / 14.4, 0, 150)).X - O.X
		local d = math.abs(x - c)
		return if d < 118 then 6 - 7 * math.clamp((d - 100) / 18, 0, 1) - (if d < 6 then 1 else 0) else -8
	end, function(x, z)
		local d = math.abs(x - (P.lugar(math.clamp(-z / 14.4, 0, 150)).X - O.X))
		return if d < 16 then M.Pavement elseif d < 60 and math.floor(z / 46) % 3 == 0 then M.Grass elseif d > 96 then M.Sand else M.Cobblestone
	end)

	local function losa(p: number, cf: CFrame, tam: Vector3): Part
		return self:solido(p, cf * CFrame.new(0, -tam.Y / 2, 0), tam)
	end
	for p = 0, 150 do
		local q = PUNTOS[p]
		local a = O + q.pos
		local sig = O + PUNTOS[p + 1].pos
		local cf = CFrame.lookAt(a, V(sig.X, a.Y, sig.Z))
		local sec = self:sec(p)
		local color = if q.zona == 4 then Color3.fromHSV((p * 0.13) % 1, 0.45, 0.62) else PASTEL[azar:NextInteger(1, #PASTEL)]
		local tipo = q.tipo
		if tipo == "azotea" then
			local grande = p % 15 == 0
			Kit.malla("azotea", cf, V(if grande then 1.15 else 1, 1, 1), { Color = color, CastShadow = true, Parent = sec })
			losa(p, cf, V(if grande then 24 else 21, 4, 21))
			-- El edificio sigue hasta la calle.
			Kit.humo({ Size = V(17, a.Y - 58 - 4, 17), CFrame = cf * CFrame.new(0, -58 - (a.Y - 62) / 2, 0), Color = color:Lerp(C(120, 120, 170), 0.35), Parent = sec })
			-- Detalles arriba, siempre a los lados del paso.
			local s = if p % 2 == 0 then 1 else -1
			local cosa = ({ "aire", "claraboya", "antena", "tanqueAgua" })[azar:NextInteger(1, 4)]
			if not grande then
				local m = Kit.malla(cosa, cf * CFrame.new(s * 7, 0, azar:NextNumber(-2, 4)) * CFrame.Angles(0, azar:NextInteger(0, 3) * math.pi / 2, 0), if cosa == "tanqueAgua" then 0.72 else 0.8, { CastShadow = true, Parent = sec })
				if cosa ~= "antena" then
					self:solido(p, CFrame.new(m.Position), V(5, m.Size.Y, 5)).Name = "Lado"
				end
			else
				Kit.malla("bandera", cf * CFrame.new(-9.5, 0, 0), 0.95, { Color = Color3.fromHSV(p / 150, 0.65, 1), CastShadow = true, Parent = sec })
				Kit.malla("antena", cf * CFrame.new(9.5, 0, 6), 0.7, { CastShadow = true, Parent = sec })
				local t = Kit.humo({ Size = V(13, 3.6, 0.6), CFrame = cf * CFrame.new(0, 0.2, 0) * CFrame.Angles(math.rad(-90), 0, 0), Transparency = 1, Parent = sec })
				Kit.rotulo(t, if p == 0 then "¡SALTA!" elseif p == 150 then "META" else tostring(p), C(255, 226, 92))
				t.CFrame = cf * CFrame.new(0, 0.32, 0) * CFrame.Angles(math.rad(90), 0, 0) * CFrame.Angles(0, 0, math.pi)
			end
		elseif tipo == "mini" then
			-- Torreta estrecha con borde de luz.
			Kit.malla("azotea", cf, V(0.58, 1, 0.58), { Color = color, CastShadow = true, Parent = sec })
			losa(p, cf, V(12.2, 4, 12.2))
			Kit.humo({ Size = V(9.5, a.Y - 62, 9.5), CFrame = cf * CFrame.new(0, -58 - (a.Y - 62) / 2, 0), Color = color:Lerp(C(120, 120, 170), 0.35), Parent = sec })
		elseif tipo == "viga" then
			Kit.malla("vigaGrua", cf * CFrame.new(0, -1, 0), 1, { Color = if q.zona == 4 then C(120, 240, 255) else Color3.new(1, 1, 1), CastShadow = true, Parent = sec })
			losa(p, cf, V(4.4, 3, 20))
			for _, k in { -8, 8 } do
				Kit.humo({ Size = V(0.35, 60, 0.35), CFrame = cf * CFrame.new(0, 30, k), Color = C(70, 74, 96), Parent = sec })
			end
			if p % 14 < 7 then
				Calidad.adorno(Kit.malla("grua", cf * CFrame.new(if p % 2 == 0 then 30 else -30, -34, -6), 1, { CastShadow = true, Parent = sec }), 1)
			end
		elseif tipo == "andamio" then
			for k = 0, 3 do
				Kit.malla("andamio", cf * CFrame.new(0, -k * 8.6, 0), V(1.05, 1, 1.05), { CastShadow = k == 0, Parent = sec })
			end
			losa(p, cf, V(9.4, 1.4, 9.4))
			Kit.humo({ Size = V(8, a.Y - 40, 8), CFrame = cf * CFrame.new(0, -34.5 - (a.Y - 40) / 2, 0), Color = C(196, 150, 110), Parent = sec })
		elseif tipo == "gondola" then
			-- Góndola de limpiacristales: va y viene de lado.
			local base = self:solido(p, cf * CFrame.new(0, -1, 0), V(9.6, 2, 9.4))
			local m = Kit.malla("gondola", cf, V(1.05, 0.7, 1.05), { Color = if q.zona == 4 then C(255, 110, 230) else C(255, 176, 66), CastShadow = true, Parent = sec })
			local cable = Kit.humo({ Size = V(0.3, 46, 0.3), CFrame = cf * CFrame.new(0, 23, 0), Color = C(70, 74, 96), Parent = sec })
			local c0 = base.CFrame
			local r1, r2 = c0:ToObjectSpace(m.CFrame), c0:ToObjectSpace(cable.CFrame)
			self:plataforma(p, base, function(t)
				local n = c0 * CFrame.new(math.sin(t * 1.15 + p) * 7.5, 0, 0)
				m.CFrame, cable.CFrame = n * r1, n * r2
				return n
			end)
		elseif tipo == "tuberia" then
			-- Pasarela de cristal entre dos edificios.
			Kit.humo({ Size = V(5.4, 0.8, 18), CFrame = cf * CFrame.new(0, -0.4, 0), Color = C(150, 226, 255), Material = M.Glass, Transparency = 0.25, CastShadow = true, Parent = sec })
			for _, k in { -1, 1 } do
				Kit.humo({ Size = V(0.7, 1.4, 18.4), CFrame = cf * CFrame.new(k * 2.9, -0.3, 0), Color = C(255, 120, 150), CastShadow = true, Parent = sec })
			end
			for k = -1, 1 do
				Kit.humo({ Size = V(6.4, 0.7, 0.9), CFrame = cf * CFrame.new(0, -1, k * 7), Color = C(90, 94, 130), Parent = sec })
			end
			losa(p, cf, V(5.6, 1.2, 18))
		elseif tipo == "cartel" then
			-- Letrero de neón: se cruza por encima.
			local col = Color3.fromHSV((p * 0.19) % 1, 0.7, 1)
			Kit.humo({ Size = V(13, 1, 9.6), CFrame = cf * CFrame.new(0, -0.5, 0), Color = C(44, 38, 74), CastShadow = true, Parent = sec })
			for _, k in { { 13.4, 0.6, 0, 5 }, { 13.4, 0.6, 0, -5 }, { 0.6, 10, 6.7, 0 }, { 0.6, 10, -6.7, 0 } } do
				Kit.humo({ Size = V(k[1], 0.7, k[2]), CFrame = cf * CFrame.new(k[3], -0.25, k[4]), Color = col, Material = M.Neon, Parent = sec })
			end
			local frente = Kit.humo({ Size = V(13, 6, 0.6), CFrame = cf * CFrame.new(0, -4, 5) * CFrame.Angles(0, math.pi, 0), Color = C(44, 38, 74), Parent = sec })
			Kit.rotulo(frente, ({ "¡VAMOS!", "NO MIRES ABAJO", "¡SIGUE!", "HOTEL LUNA", "PIZZA", "CINE" })[p % 6 + 1], col:Lerp(Color3.new(1, 1, 1), 0.3))
			losa(p, cf, V(13, 1.4, 10))
			Kit.humo({ Size = V(3, a.Y - 2, 3), CFrame = cf * CFrame.new(0, -a.Y / 2 - 1, 0), Color = C(70, 64, 104), Parent = sec })
		end
		-- Láseres intermitentes en la noche y barras que barren en los rascacielos.
		if p % 15 ~= 0 and p > 20 and p % 7 == 0 and tipo == "azotea" then
			self:barra(p, cf)
		end
		-- Ciudad alrededor
		for _, s in { -1, 1 } do
			if (p + (if s > 0 then 0 else 1)) % 3 == 0 then
				local n = ({ "edificioA", "edificioB", "edificioC" })[azar:NextInteger(1, 3)]
				local x = s * azar:NextNumber(46, 78)
				local e = azar:NextNumber(0.7, 1.35)
				local w = (cf * CFrame.new(x, 0, 0)).Position
				Kit.malla(n, CFrame.new(w.X, 5, w.Z) * CFrame.Angles(0, azar:NextInteger(0, 3) * math.pi / 2, 0), V(1, e, 1), { Color = if q.zona == 4 then Color3.fromHSV(azar:NextNumber(0.55, 0.9), 0.4, 0.7) else PASTEL[azar:NextInteger(1, #PASTEL)], CastShadow = false, Parent = sec })
			end
		end
		if p % 9 == 4 then
			local w = (cf * CFrame.new(if p % 2 == 0 then 24 else -24, 30 + p % 5 * 6, 0)).Position
			Calidad.adorno(Kit.malla("nube", CFrame.new(w), 1.6 + p % 3 * 0.5, { Parent = sec }), 2)
		end
		if p % 20 == 10 then
			local g = Kit.malla("globoAire", cf * CFrame.new(if p % 40 == 10 then 36 else -36, 26, 0), 0.9, { Color = Color3.fromHSV((p * 0.07) % 1, 0.6, 1), Parent = sec })
			local g0 = g.CFrame
			self:movil(p, function(t)
				g.CFrame = g0 * CFrame.new(0, math.sin(t * 0.6 + p) * 3, 0)
			end)
		end
	end
	-- Azotea final: corona, focos y vallas.
	local cf = self:en(150)
	local f = self:sec(150)
	local corona = Kit.malla("corona", cf * CFrame.new(0, 16, 0), 1.6, { Parent = f })
	local c0 = corona.CFrame
	self:movil(150, function(t)
		corona.CFrame = c0 * CFrame.new(0, math.sin(t * 1.6), 0) * CFrame.Angles(0, t, 0)
	end)
	for _, s in { -1, 1 } do
		Kit.malla("bandera", cf * CFrame.new(s * 10, 0, -8), 1.1, { Color = C(255, 196, 60), CastShadow = true, Parent = f })
		Kit.humo({ Shape = Enum.PartType.Cylinder, Size = V(90, 3, 3), CFrame = cf * CFrame.new(s * 11, 40, 8) * CFrame.Angles(0, 0, math.rad(90 + s * 14)), Color = if s > 0 then C(120, 240, 255) else C(255, 110, 230), Material = M.Neon, Transparency = 0.75, Parent = f })
	end
	self:solido(150, cf * CFrame.new(0, 6, -11), V(26, 14, 1))
end

-- Barra láser que gira despacio sobre la azotea: se salta.
function P:barra(p: number, cf: CFrame)
	local sec = self:sec(p)
	local poste = Kit.malla("barrido", cf, V(0.8, 0.86, 0.8), { CastShadow = true, Parent = sec })
	local rel = cf:ToObjectSpace(poste.CFrame)
	self:movil(p, function(t, _, r)
		local a = cf * CFrame.Angles(0, t * 1.7, 0)
		poste.CFrame = a * rel
		if r then
			local q = a:PointToObjectSpace(r.Position)
			if math.abs(q.X) < 9.6 and math.abs(q.Z) < 1.6 and q.Y < 5 and q.Y > -1 then
				self:golpe(a * V(q.X, 1, q.Z - math.sign(q.X) * 4), 42, 0.7)
			end
		end
	end)
end

return P
