--!strict
-- Texturas propias (blancas, se tiñen) y sonidos. Los sonidos son de «Pro Sound Effects», libres dentro de Roblox.
local function a(id: number): string
	return "rbxassetid://" .. id
end

return {
	tex = {
		destello = a(98611427963426), hoja = a(88458495404391), vineta = a(109336779299027), vortice = a(103404079595329),
		onda = a(126143467732719), copo = a(118705425059490), humo = a(91694296790224), trama = a(102617984257909),
		tajo = a(138298690355588), petalo = a(71692633521128), lineas = a(133251130576514), grieta = a(107032180961168),
		polvo = a(136155507491074), sello = a(70917096801382), llama = a(134408532979336), brillo = a(74766535645979),
		haz = a(120262542704621), aro = a(140039063916624), gota = a(96080669059580), electrico = a(109772356358823),
	},
	-- nombre = { id, volumen, velocidad, segundos máximos }
	sonidos = {
		boton = { a(9119717523), 0.5, 1.1, 1 }, evento = { a(9126073001), 0.35, 1.1, 2 }, malo = { a(9113867249), 0.3, 0.7, 2 },
		control = { a(9126073318), 0.6, 1, 3 }, cuenta = { a(9118777437), 0.35, 1, 1 }, portal = { a(9116422213), 0.8, 1, 3 },
		caida = { a(9120585252), 0.5, 1, 4 }, resorte = { "rbxasset://sounds/snap.mp3", 0.8, 1.3, 2 }, golpe = { a(9117969687), 0.9, 1, 2 },
		viaje = { a(9125805579), 0.6, 1, 3 }, golpazo = { a(9120728815), 0.9, 0.9, 2 }, escudo = { a(9119072660), 0.5, 1.3, 2 },
		victoria = { "rbxasset://sounds/victory.wav", 0.9, 1, 6 }, aplausos = { a(9120974911), 0.5, 1, 6 },
		explosion = { a(9126102254), 0.8, 1, 5 }, explosion2 = { a(9117876706), 0.7, 1.1, 5 }, trueno = { a(9126099928), 0.8, 1, 6 },
		trueno2 = { a(9126099935), 0.8, 1, 6 }, carga = { a(9125973882), 0.7, 1, 3 }, laser = { a(9116226710), 0.7, 0.8, 5 },
		viento = { a(9120698415), 0.7, 1, 12 }, terremoto = { a(9114224354), 0.9, 1, 10 }, rocas = { a(9118693444), 0.6, 1, 5 },
		agua = { a(9119476512), 0.8, 0.8, 8 }, hielo = { a(9125611312), 0.8, 1, 3 }, fuego = { a(9114446852), 0.7, 1, 4 },
		globo = { a(9113263649), 0.6, 1, 2 }, fuegos = { a(9114447104), 0.6, 1, 5 }, sonico = { a(9120769331), 0.7, 1.2, 4 },
		rugido = { a(9113980319), 0.9, 0.8, 5 }, espada = { a(9120972321), 0.8, 1, 2 }, metal = { a(9119746592), 0.6, 1, 2 },
		gong = { a(9114630316), 0.6, 1, 6 }, magia = { a(9125648149), 0.7, 1, 4 }, vacio = { a(9126102694), 0.7, 1, 5 },
		electrico = { a(9114277757), 0.5, 1, 2 }, slime = { a(9112752910), 0.5, 1, 1 }, puf = { a(9116385087), 0.4, 1.3, 2 },
		alarma = { a(9119071955), 0.5, 1, 4 },
		claxon = { a(9113013987), 0.45, 1, 1 }, claxon2 = { a(9114402335), 0.35, 1, 1 }, bocina = { a(9114075649), 0.45, 1, 1.6 }, silbato = { a(9119627875), 0.6, 1, 3 },
		pasa = { a(9126229255), 0.4, 1, 1.2 }, bote = { a(9119322058), 0.6, 1, 1 }, ficha = { a(9120950824), 0.35, 1.5, 0.7 },
	} :: { [string]: { any } },
}
