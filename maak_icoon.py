import cairocffi as cairo, math
from PIL import Image
S=512
sf=cairo.ImageSurface(cairo.FORMAT_ARGB32,S,S); c=cairo.Context(sf)
def rr(x,y,w,h,r):
    c.new_sub_path(); c.arc(x+w-r,y+r,r,-math.pi/2,0); c.arc(x+w-r,y+h-r,r,0,math.pi/2)
    c.arc(x+r,y+h-r,r,math.pi/2,math.pi); c.arc(x+r,y+r,r,math.pi,1.5*math.pi); c.close_path()
g=cairo.LinearGradient(0,0,0,S); g.add_color_stop_rgb(0,0.11,0.14,0.20); g.add_color_stop_rgb(1,0.05,0.05,0.07)
rr(8,8,S-16,S-16,96); c.set_source(g); c.fill_preserve(); c.set_source_rgb(0.27,0.40,0.55); c.set_line_width(8); c.stroke()
# blad papier
rr(118,78,250,340,22); c.set_source_rgb(0.97,0.97,0.98); c.fill()
c.set_source_rgb(0.75,0.20,0.18); rr(118,78,250,52,22); c.fill(); c.rectangle(118,108,250,22); c.fill()
c.set_source_rgb(1,1,1); c.select_font_face('DejaVu Sans',0,1); c.set_font_size(34); c.move_to(196,117); c.show_text('PDF')
# velden
for i,y in enumerate((160,222)):
    rr(142,y,200,40,8); c.set_source_rgb(0.80,0.88,0.97); c.fill_preserve(); c.set_source_rgb(0.30,0.48,0.66); c.set_line_width(4); c.stroke()
# dropdown-pijltje in tweede veld
c.set_source_rgb(0.30,0.48,0.66); c.move_to(312,236); c.line_to(330,236); c.line_to(321,248); c.close_path(); c.fill()
# vinkjes
for i,y in enumerate((290,340)):
    rr(142,y,34,34,6); c.set_source_rgb(0.80,0.88,0.97); c.fill_preserve(); c.set_source_rgb(0.30,0.48,0.66); c.set_line_width(4); c.stroke()
    c.set_source_rgb(0.55,0.58,0.64); c.set_line_width(8); c.set_line_cap(1); c.move_to(192,y+17); c.line_to(300-i*40,y+17); c.stroke()
c.set_source_rgb(0.18,0.62,0.36); c.set_line_width(7); c.set_line_cap(1); c.set_line_join(1); c.move_to(149,307); c.line_to(157,316); c.line_to(170,298); c.stroke()
# pen
c.save(); c.translate(372,330); c.rotate(math.radians(40))
c.set_source_rgb(0.85,0.66,0.25); rr(-20,-150,40,170,8); c.fill()
c.set_source_rgb(0.30,0.32,0.38); c.rectangle(-20,-150,40,28); c.fill()
c.set_source_rgb(0.95,0.85,0.68); c.move_to(-20,20); c.line_to(20,20); c.line_to(0,62); c.close_path(); c.fill()
c.set_source_rgb(0.15,0.15,0.18); c.move_to(-7,48); c.line_to(7,48); c.line_to(0,62); c.close_path(); c.fill()
c.restore()
sf.write_to_png('assets/icon512.png')
im=Image.open('assets/icon512.png').convert('RGBA')
im.resize((256,256),Image.LANCZOS).save('assets/icon256.png'); im.resize((128,128),Image.LANCZOS).save('assets/icon128.png')
im.save('assets/icon.ico',format='ICO',sizes=[(16,16),(24,24),(32,32),(48,48),(64,64),(128,128),(256,256)])
