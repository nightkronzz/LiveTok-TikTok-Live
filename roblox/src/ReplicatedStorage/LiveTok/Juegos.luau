--!strict
-- Lista de juegos. Tiene que coincidir con rust/src/roblox.rs y public/roblox.js (id y letra).
-- El código que muestra LiveTok empieza con la letra del juego elegido: T-ABCD2345.
export type Juego = { id: string, letra: string, nombre: string, titulo: string, unidad: string, icono: string, color: Color3, color2: Color3, pista: string }

local Juegos = {
	orden = { "torre", "rey", "isla", "autopista", "rieles", "cielo", "parkour", "bola", "domino" },
	torre = { id = "torre", letra = "T", nombre = "Torre", titulo = "LA TORRE", unidad = "escalones", icono = "🗼", color = Color3.fromRGB(124, 92, 255), color2 = Color3.fromRGB(56, 214, 255), pista = "Sube 300 escalones. Tus espectadores te ayudan… o te tiran." },
	rey = { id = "rey", letra = "R", nombre = "Rey de la Montaña", titulo = "REY DE LA MONTAÑA", unidad = "segundos", icono = "👑", color = Color3.fromRGB(255, 176, 32), color2 = Color3.fromRGB(255, 94, 58), pista = "Quédate en la cima junto al trono. ¡Que no te bajen!" },
	isla = { id = "isla", letra = "I", nombre = "Isla de Desastres", titulo = "ISLA DE DESASTRES", unidad = "segundos", icono = "🌋", color = Color3.fromRGB(255, 77, 94), color2 = Color3.fromRGB(255, 160, 60), pista = "Sobrevive a tornados, tsunamis y volcanes." },
	autopista = { id = "autopista", letra = "A", nombre = "Autopista", titulo = "AUTOPISTA", unidad = "metros", icono = "🚗", color = Color3.fromRGB(255, 90, 80), color2 = Color3.fromRGB(255, 200, 70), pista = "Corre 400 metros entre el tráfico. Tu público manda más coches." },
	rieles = { id = "rieles", letra = "V", nombre = "Rieles", titulo = "RIELES", unidad = "metros", icono = "🚂", color = Color3.fromRGB(46, 196, 140), color2 = Color3.fromRGB(190, 240, 90), pista = "Salta barreras, sube a los vagones y esquiva los trenes." },
	cielo = { id = "cielo", letra = "C", nombre = "Carrera al Cielo", titulo = "CARRERA AL CIELO", unidad = "metros", icono = "☁", color = Color3.fromRGB(80, 170, 255), color2 = Color3.fromRGB(255, 170, 220), pista = "Sube entre nubes, molinos y ventiladores hasta el templo." },
	parkour = { id = "parkour", letra = "P", nombre = "Parkour", titulo = "PARKOUR", unidad = "plataformas", icono = "🏙", color = Color3.fromRGB(255, 92, 170), color2 = Color3.fromRGB(120, 110, 255), pista = "Salta de azotea en azotea por toda la ciudad." },
	bola = { id = "bola", letra = "B", nombre = "Bola Loca", titulo = "BOLA LOCA", unidad = "metros", icono = "🔮", color = Color3.fromRGB(255, 130, 60), color2 = Color3.fromRGB(255, 110, 200), pista = "Rueda dentro de tu bola hasta la meta sin caerte." },
	domino = { id = "domino", letra = "D", nombre = "Dominó", titulo = "DOMINÓ", unidad = "fichas", icono = "🎴", color = Color3.fromRGB(120, 220, 110), color2 = Color3.fromRGB(70, 200, 255), pista = "Corre para poner fichas. ¡Que no te las tiren!" },
} :: any

function Juegos.porLetra(l: string): Juego?
	for _, id in Juegos.orden do
		if Juegos[id].letra == l then
			return Juegos[id]
		end
	end
	return nil
end

return Juegos
