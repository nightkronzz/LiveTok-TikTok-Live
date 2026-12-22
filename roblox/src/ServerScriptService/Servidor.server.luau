--!nonstrict
-- Servidor: conecta a cada jugador con su LiveTok, comprueba que el código sea del juego en el que está,
-- filtra los nombres y guarda el código de cada juego. El mapa y los efectos se crean en el cliente
-- (cada servidor es para un solo jugador).
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local TextService = game:GetService("TextService")
local DataStoreService = game:GetService("DataStoreService")

local Puente = require(script.Parent:WaitForChild("Puente"))
local LT = ReplicatedStorage:WaitForChild("LiveTok")
local Acciones = require(LT:WaitForChild("Acciones"))
local Juegos = require(LT:WaitForChild("Juegos"))

local red = Instance.new("RemoteEvent")
red.Name = "Red"
red.Parent = ReplicatedStorage

local sesiones = {}
local almacen = nil
pcall(function()
	almacen = DataStoreService:GetDataStore("LiveTokCodigo")
end)

-- Roblox exige filtrar cualquier texto que venga de fuera antes de mostrarlo.
local nombres, cuantos = {}, 0
local function filtrar(jugador: Player, texto: any): string
	if type(texto) ~= "string" or texto == "" then
		return "Alguien"
	end
	local clave = jugador.UserId .. ":" .. texto
	if nombres[clave] then
		return nombres[clave]
	end
	local ok, limpio = pcall(function()
		return TextService:FilterStringAsync(texto, jugador.UserId):GetNonChatStringForUserAsync(jugador.UserId)
	end)
	if not ok then
		return "Alguien"
	end
	if cuantos > 500 then
		nombres, cuantos = {}, 0
	end
	nombres[clave] = limpio
	cuantos += 1
	return limpio
end

-- Un solo código por jugador, con los juegos en los que ya lo usó: { codigo = "ABCD2345", juegos = { torre = true } }
local function guardar(jugador: Player, s: any)
	if not almacen or s.guardado then
		return
	end
	s.guardado = true
	task.spawn(pcall, almacen.SetAsync, almacen, "u" .. jugador.UserId, { codigo = s.memoria.codigo, juegos = s.memoria.juegos })
end

local function parar(s: any)
	s.vuelta += 1
	s.codigo = nil
end

local function escuchar(jugador: Player, codigo: string, juego: string)
	local s = sesiones[jugador]
	if not s then
		return
	end
	s.vuelta += 1
	s.codigo = codigo
	local mia = s.vuelta
	local function viva(): boolean
		return sesiones[jugador] == s and s.vuelta == mia
	end
	local function decir(d: any)
		red:FireClient(jugador, "conexion", d)
	end
	local letra = Juegos[juego].letra
	decir({ estado = "conectando" })

	local cursor, fallos, ultimoEvento, ajeno = nil, 0, 0, false
	while viva() do
		local estado = { jugador = jugador.DisplayName, mapa = juego, paso = s.estado.paso, total = s.estado.total }
		local r, motivo = Puente.pedir(codigo, cursor, estado)
		if not viva() then
			return
		end
		if r and r.ok == false then
			s.codigo = nil
			s.memoria = { juegos = {} }
			decir({ estado = "mal" })
			return
		elseif r then
			if cursor == nil or fallos > 0 then
				decir({ estado = "conectado", codigo = letra .. "-" .. codigo })
			end
			if cursor == nil then
				if s.memoria.codigo ~= codigo then
					s.memoria = { codigo = codigo, juegos = {} }
				end
				if not s.memoria.juegos[juego] then
					s.memoria.juegos[juego] = true
					s.guardado = false
				end
				guardar(jugador, s)
			end
			fallos = 0
			cursor = tonumber(r.cur) or cursor or 0
			for _, e in r.ev or {} do
				-- LiveTok marca cada evento con el juego que tiene elegido. Si es otro, se avisa y no se aplica.
				local g = type(e) == "table" and e.g
				if type(g) == "string" and Juegos[g] and g ~= juego then
					if not ajeno then
						ajeno = true
						decir({ estado = "cambiado", juego = g })
					end
					continue
				elseif ajeno and g == juego then
					ajeno = false
					decir({ estado = "conectado", codigo = letra .. "-" .. codigo })
				end
				local ev = Acciones.validar(e)
				if ev then
					ultimoEvento = os.clock()
					ev.by = filtrar(jugador, ev.by)
					red:FireClient(jugador, "evento", ev)
				end
			end
		else
			fallos += 1
			if fallos == 2 then
				decir({ estado = "reintentando" })
			end
			warn("[LiveTok] puente: " .. tostring(motivo))
		end
		-- Rápido mientras hay actividad; más lento en reposo o si falla la conexión.
		task.wait(if fallos > 0 then math.min(10, 1.5 * fallos) elseif os.clock() - ultimoEvento < 60 then 0.8 else 1.5)
	end
end

red.OnServerEvent:Connect(function(jugador: Player, tipo: any, dato: any)
	local s = sesiones[jugador]
	if not s then
		return
	end
	if tipo == "codigo" and type(dato) == "table" then
		if os.clock() - s.ultimoIntento < 1 then
			return
		end
		s.ultimoIntento = os.clock()
		local juego = if type(dato.juego) == "string" and table.find(Juegos.orden, dato.juego) then dato.juego else nil
		local letra, c = Puente.limpiarCodigo(dato.codigo)
		if not juego or not c then
			red:FireClient(jugador, "conexion", { estado = "mal" })
			return
		end
		if letra == "" then
			red:FireClient(jugador, "conexion", { estado = "sinletra" })
			return
		end
		local de = Juegos.porLetra(letra)
		if not de then
			red:FireClient(jugador, "conexion", { estado = "mal" })
		elseif de.id ~= juego then
			red:FireClient(jugador, "conexion", { estado = "otro", juego = de.id })
		else
			task.spawn(escuchar, jugador, c, juego)
		end
	elseif tipo == "salir" then
		parar(s)
	elseif tipo == "estado" and type(dato) == "table" then
		s.estado = { paso = tonumber(dato.paso) or 0, total = tonumber(dato.total) or 0 }
	elseif tipo == "mapa" and type(dato) == "string" and table.find(Juegos.orden, dato) then
		-- Llegó a un mapa: si ya usó su código en este juego, se conecta solo; si no, se le pide.
		if s.codigo then
			return
		end
		if not s.leido and almacen then
			s.leido = true
			local ok, g = pcall(almacen.GetAsync, almacen, "u" .. jugador.UserId)
			if ok and type(g) == "table" and type(g.codigo) == "string" and type(g.juegos) == "table" then
				s.memoria, s.guardado = { codigo = g.codigo, juegos = g.juegos }, true
			end
		end
		if sesiones[jugador] ~= s or s.codigo then
			return
		end
		local _, c = Puente.limpiarCodigo(s.memoria.codigo)
		if c and s.memoria.juegos[dato] then
			task.spawn(escuchar, jugador, c, dato)
		else
			red:FireClient(jugador, "pedir")
		end
	end
end)

local function entra(jugador: Player)
	sesiones[jugador] = { codigo = nil, vuelta = 0, estado = { paso = 0, total = 0 }, ultimoIntento = 0, memoria = { juegos = {} } }
end
Players.PlayerAdded:Connect(entra)
for _, j in Players:GetPlayers() do
	if not sesiones[j] then
		entra(j)
	end
end
Players.PlayerRemoving:Connect(function(jugador)
	sesiones[jugador] = nil
end)
