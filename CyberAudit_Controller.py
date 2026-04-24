import socket
import cv2
import numpy as np
import pygame

# Configuration
UDP_IP = "0.0.0.0"
UDP_PORT = 5000
# IMPORTANT : Vérifie bien que l'IP de ton itel A70 est toujours .77
PHONE_IP = "192.168.137.77" 

# Initialisation du socket
sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
sock.bind((UDP_IP, UDP_PORT))
# On ajoute un timeout de 0.01 seconde pour ne pas bloquer la fenêtre
sock.settimeout(0.01)

# Initialisation de Pygame
pygame.init()
screen_control = pygame.display.set_mode((360, 640))
pygame.display.set_caption("CyberAudit - Contrôle Distant")

print(f"En attente du flux sur le port {UDP_PORT}...")

running = True
clock = pygame.time.Clock()

try:
    while running:
        # 1. RÉCEPTION VIDÉO (Non-bloquante grâce au timeout)
        try:
            data, addr = sock.recvfrom(65507)
            # Pour l'instant on ne traite pas l'image, on vérifie juste la réception
            # nparr = np.frombuffer(data, np.uint8)
            # frame = cv2.imdecode(nparr, cv2.IMREAD_COLOR)
            # if frame is not None:
            #     cv2.imshow("Flux Mobile", frame)
        except socket.timeout:
            # Si pas d'image, on remplit juste en noir pour garder la fenêtre active
            screen_control.fill((20, 20, 20)) 
        except ConnectionResetError:
            pass # Ignore l'erreur 10054

        # 2. CAPTURE DES ÉVÉNEMENTS (SOURIS & CLAVIER)
        for event in pygame.event.get():
            if event.type == pygame.QUIT:
                running = False

            # Clic de Souris
            if event.type == pygame.MOUSEBUTTONDOWN:
                x, y = event.pos
                # On adapte (360x640 -> 720x1280)
                cmd = f"CLICK:{x*2},{y*2}"
                try:
                    sock.sendto(cmd.encode(), (PHONE_IP, UDP_PORT))
                    print(f"Envoi Clic : {cmd}")
                except Exception as e:
                    print(f"Erreur envoi : {e}")

            # Clavier
            if event.type == pygame.KEYDOWN:
                if event.key == pygame.K_RETURN:
                    sock.sendto(b"KEY:66", (PHONE_IP, UDP_PORT))
                elif event.key == pygame.K_BACKSPACE:
                    sock.sendto(b"KEY:67", (PHONE_IP, UDP_PORT))
                else:
                    char = event.unicode
                    if char:
                        sock.sendto(f"TEXT:{char}".encode(), (PHONE_IP, UDP_PORT))

        pygame.display.flip()
        clock.tick(60) # Limite à 60 FPS pour ne pas surcharger ton CPU

finally:
    pygame.quit()
    cv2.destroyAllWindows()
    sock.close()