-- Made from this entity's Logic graph.

function on_hit(self, other, speed, part)
    -- Is hit
    self.hit_by = other
    self.hit_part = part
    if speed >= 2 and ("leg" == "" or string.find(part, "leg", 1, true)) then
        gabe.fall(self, ("#" .. self.id), 2, 40)
    end
end
