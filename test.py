import pygame

window = pygame.display.set_mode((500,500))
Running = True

while Running:

	for event in pygame.event.get():
		if event.type == pygame.QUIT:
			Running = False
			
	window.fill((255,0,0))

	pygame.display.update()		
